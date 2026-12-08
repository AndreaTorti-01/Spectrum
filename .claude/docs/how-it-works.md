# How Spectrum works

Read this before changing what Spectrum does to Windows: profiles, associations, HDR, reconcile. The module
docs (`//!` at the top of each file) hold the details; this is the map.

## Modules

- `src/main.rs`: CLI shell. Switches, single instance, then the library. `--wcs` (the association helper) is
  handled first, before any UI setup.
- `src/app/`: state and glue. `snapshot` builds what the windows show, `apply` runs their actions,
  `reconcile` restores profiles, `files` names and restores profile files, `window` is the hidden message
  window and its loop.
- `src/ui/`: custom-drawn GDI windows (main, gamut, profiles, tray menu replica), widgets, design tokens.
- `src/wcs.rs`: color folder files and per-user associations. `src/wcs_helper.rs`: runs the association
  calls outside the package (below).
- `src/monitors.rs`: enumeration (QueryDisplayConfig), EDID from the registry, stable keys, HDR on/off,
  SDR content brightness. `src/sdr_ramp.rs`: walks the SDR level smoothly.
- `src/edid.rs`, `src/icc_write.rs`, `src/icc_read.rs`, `src/color.rs`: parsing, profile building, color math.
- `src/dxgi.rs`: what Windows reports for the monitor's HDR luminance.
- `src/autostart.rs`: the package's startup task. `src/tray.rs`: notification-area icon and menu.
- `src/render.rs`, `src/showcase.rs`: off-screen screenshots on fixed data. `src/debug/`: the `--debug-*`
  switches.

## Profiles

- **From the EDID.** The monitor sends its EDID over the cable; Windows keeps a copy in the registry.
  Spectrum reads the primaries, white point and gamma from it and writes an ICC v4.3 matrix/TRC profile into
  the Windows color folder, named `Spectrum <monitor> <key> SDR (EDID).icm` with the description
  `<monitor> SDR (EDID)`.
- **HDR.** An MHC2 profile in the byte layout of the Windows HDR Calibration app: minimum and peak luminance,
  full-frame luminance, a saturation matrix toward BT.2020 and identity LUTs. Each change writes the other of
  two names (`... HDR (EDID) A.icc` / `B.icc`), so Windows always sees a changed file.
- **Reference spaces.** sRGB is Windows' own profile. Display P3, Adobe RGB, ProPhoto RGB, Rec. 2020 and
  DCI-P3 are generated on first use as `Spectrum <space>.icm`, described by the plain space name.
- Spectrum's own files all start with `Spectrum `; that prefix is how "Remove all Spectrum profiles" and the
  windows recognize them.

## Associations from the package

Associations are per-user registry data. A packaged app's HKCU writes go to a private copy only the package
sees, so Windows would never apply them. Windows gives a process package identity by where its exe lives:
a copy of `Spectrum.exe` outside the install folder runs without one. In the package, `wcs_helper` keeps such
a copy in the package's `LocalCache\Helper` folder (removed on uninstall, refreshed when the exe changes) and
runs every association call in it, reads included: `Spectrum.exe --wcs query|associate|set-default|
disassociate|user-scope <\\.\DISPLAYn> ...`, answering on stdout. A call takes about 20 ms; queries are
cached for 800 ms and any change clears the cache. If the copy can't run (for example Smart App Control
blocks an unsigned exe), the call falls back to the in-package one and logs it. Outside the package (tests,
`cargo run`) everything runs in-process.

## Driver updates and reconcile

Monitors are keyed by EDID identity (manufacturer, product, serial), not device path. Spectrum keeps a copy
of every profile it writes in `%APPDATA%\Spectrum\profiles`. Reconcile runs at startup, on display changes and
after sleep: it puts back a profile file or association a driver update dropped. It doesn't fight the user:
if they picked another default in Windows, the config follows it.

## Per-user, no admin

Standard users can create files in the color folder, and associations have a per-user scope; Spectrum uses
both. The Microsoft Store installs the package for the current user. Start with Windows is the package's
startup task.
