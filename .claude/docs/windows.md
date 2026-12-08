# Windows and MSIX gotchas

Read this before touching `src/wcs*.rs`, `src/monitors.rs`, `src/dxgi.rs`, `src/autostart.rs` or `packaging/`.
Each point was learned on Windows 11 26300 and cost time once.

## The package

- **HKCU writes are private.** A packaged app's HKCU writes go to a private hive only the package sees
  (the package's own reads, including `--debug-dump`, agree with them; Windows doesn't). That is why associations go
  through `wcs_helper` ([how-it-works](how-it-works.md)). The Store refuses `unvirtualizedResources`, the
  manifest way around it. Check what Windows sees by reading the real key from a normal shell;
  `Invoke-CommandInDesktopPackage ... -Command reg.exe` shows the package's view.
- **Package identity follows the exe's location.** Any exe inside the install folder gets it, however it is
  started: `PROC_THREAD_ATTRIBUTE_DESKTOP_APP_POLICY` (all three flags, one or two hops) did not break a
  child out. A copy of the exe elsewhere runs without identity, with or without the attribute.
- **The copy is unsigned.** The Store signs the package, not the files in it, so the helper copy has no
  signature. Smart App Control (off on the owner's PC) would block it; `wcs_helper` then falls back.
- **AppData is redirected.** Writes to `%APPDATA%` go to the package's `LocalCache\Roaming`, except into a
  folder that existed before install (`%APPDATA%\Spectrum` from a 0.1 install keeps being written in place).
  Reads fall back to the real folder either way.
- **Removing the package deletes `LocalCache`**, the config of a fresh install with it.
  `build-msix.ps1 -Register` removes the package first, so back the config up before re-registering if the
  test depends on it.
- **Startup task.** Startup-folder shortcuts and Run keys don't work from a package. "Start with Windows" is
  the manifest's `windows.startupTask` (`SpectrumStartup`, runs `--tray`), toggled through the WinRT
  `StartupTask` API; it needs package identity.

## Color APIs

- `ColorProfileGetDisplayList` returns nothing. List associations with `WcsEnumColorProfiles`.
- `ColorProfileAddDisplayAssociation(setAsDefault)` is ignored for an already associated profile. Use
  `ColorProfileSetDisplayDefaultAssociation`, then read the default back (`wcs::set_default`).
- HDR profiles mirror the Windows HDR Calibration app byte for byte (`tests/fixtures/hdr_calibration_app.icc`,
  checked by a test): `lumi` is full-frame nits, MHC2 holds min/peak, the MHC2 matrix is XYZ to XYZ, and
  colorants and white point are raw D65, not D50-adapted.
- Windows applies a new HDR profile's min, peak and full-frame within about a second. Read them back through
  `IDXGIOutput6::GetDesc1` on a fresh factory (`src/dxgi.rs`): DXGI caches per factory.

## Display settings

- "SDR content brightness" is `nits = 80 + 4 * slider` (raw `nits * 1000 / 80`), set with the undocumented
  `DISPLAYCONFIG_DEVICE_INFO` type `0xFFFFFFEE`. Send the final flag byte 1: with 0 (a preview) the GET
  reports the new level but the screen doesn't change. A set takes about 1 ms. With HDR off the GET reports
  80 nits whatever the stored setting is, so read it while HDR is on.
