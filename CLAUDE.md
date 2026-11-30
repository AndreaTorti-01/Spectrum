# Spectrum

Rust Windows tray app that builds ICC and HDR (MHC2) profiles from a monitor's EDID and applies them per monitor. Library in `src/lib.rs`, thin CLI shell in `src/main.rs`. The showcase website is in `site/` (Vite + TypeScript).

Owner: Andrea Torti (MIT). Repo `https://github.com/AndreaTorti-01/Spectrum`, site `https://andreatorti-01.github.io/Spectrum/`. Shipping a version or redeploying the site follows the `release` skill.

## Commands

Run in PowerShell. `%USERPROFILE%\.cargo\bin` may not be on PATH in a fresh shell, so prepend it.

```
rustup default stable-x86_64-pc-windows-gnu    # once; GNU target, no Visual Studio
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release                          # also writes target\spectrum.ico, target\msix-assets, target\store-tile.png
powershell -ExecutionPolicy Bypass -File packaging\build-msix.ps1 [-Register]   # Windows SDK; target\Spectrum-X.Y.Z.msix, or -Register installs the layout (Developer Mode)
cd site; npm ci; npm run build                 # also: dev, preview (127.0.0.1:4173), images, demo, banner
```

CI (`.github/workflows/ci.yml`) runs the cargo checks, then builds the MSIX package.

Distribution is the Microsoft Store (MSIX, `packaging/`). The Store signs the package, so there is no code signing here. Branches: `dev` collects work and goes to a Partner Center package flight, `main` gets release merges and public submissions, `legacy` is the frozen 0.1 line with the Inno installer (don't push to it). Listing text, the `runFullTrust` justification and the certification notes are in `packaging/store-listing.md`.

## Hard rules

- The only dependency is `windows-sys`, and `build.rs` is dependency-free too (it writes the `.rsrc` COFF object itself, so there is no windres or .rc file). Keep it that way unless there's a strong reason: it keeps builds small and the GNU toolchain enough.
- UI is custom-drawn GDI in `src/ui/`. Prefer extending that over comctl controls, which would not match the theme. The design language (spacing grid, control height, type ramp, button variants, when to hide or disable) is written down and tokenized in `src/ui/design.rs`; build layouts from its tokens and draw with the `src/ui/widgets/` components, so the windows stay consistent.
- Everything is per-user. Avoid anything that needs admin; it would break the zero-prompt install.
- The app theme follows the Windows setting. `--theme light|dark` is for screenshots.
- The MSIX package installs and removes the app; the exe never installs itself. "Start with Windows" is the manifest's `windows.startupTask` (`SpectrumStartup`, runs `--tray`), toggled through the WinRT `StartupTask` API in `src/autostart.rs`. Startup-folder shortcuts and Run keys don't work from a package (AppData writes are redirected).
- Store policy: change nothing in Windows until the user acts (no first-run setup), and keep "Remove all Spectrum profiles" working, since an MSIX uninstall can't run code.
- Release profile is `panic = "abort"`. A panic or a `RefCell` double borrow kills the tray app. Release borrows before calling back into Win32.

## Testing

Prefer unit tests (`tests/core.rs`, in-module tests) and the headless `--debug-*` switches over driving the UI for functional checks: the switches go through the same dispatch path the windows use, and they are repeatable. Scripted clicking, typing or dragging is flaky and takes over the owner's screen, but it's fine when you're exploring. Opening windows to look at them is normal.

The exe is GUI-subsystem, so a plain call prints nothing. Capture output with:

```
Start-Process -Wait -WindowStyle Hidden target\release\Spectrum.exe -ArgumentList '--debug-dump','--out',"$env:TEMP\dump.txt"
```

Switches (each takes `--out <file>`; monitor numbers are the 1-based numbers in the UI):

- `--debug-dump [--json]`: monitors, EDID keys, defaults, associations. Read-only. `site/src/data/monitor.json` comes from `--json`.
- `--debug-edid <n>`: "Read from monitor" flow. Writes a profile into the color folder.
- `--debug-sdr <n> <option-index>`, `--debug-hdr <n> <min>,<peak>,<full>,<sat>`, `--debug-hdr-reset <n>`, `--debug-hdr-toggle <n> on|off`, `--debug-autostart on|off`, `--debug-sdr-white <n> [nits]`, `--debug-delete-profile <file name>`, `--debug-remove-all`: the matching UI actions, headless. `--debug-autostart` only works in the packaged build (run it through the `spectrum.exe` alias). They change real settings (delete only files you created for the test).
- `--debug-dxgi <n>`: min, max and full-frame luminance, primaries and color space that Windows reports for the monitor (also in `--debug-dump`). Read-only.
- `--debug-wipe <n>` removes Spectrum's associations (simulates a driver update); `--debug-reconcile` runs reconcile once.
- `--debug-tray-cmd <id>`: runs a tray menu command in the running instance.
- `--render main|gamut|profiles|hdr|traymenu|layout|demo --theme light|dark --scale <f> [--frame] --out <file>`: off-screen screenshots (`src/render.rs`). No window opens. See the `screenshots` skill.
- `--debug-open main|main-hdr|gamut|profiles|traymenu|gamut-showcase|profiles-showcase|traymenu-showcase`, `--debug-scale`: open the real windows to look at them.
- `--render`, `main-hdr` and `*-showcase` use `src/showcase.rs`: fixed data from the QD-OLED EDID fixture, so they look the same on any machine. Extend that module when the UI gains state.

Before changing the owner's real color settings (default profile, associations, HDR state, SDR content brightness), take a `--debug-dump` and plan to restore it afterwards; ask first if the change isn't part of the task. The recipe that worked every time: dump, run the switch with `--out`, dump again and compare, put back whatever the test changed with the matching switch (for example `--debug-sdr-white 1 <original nits>`), and confirm a final dump matches the first. HDR toggles flash the screen. `examples/sysprobe.rs` is a read-only probe.

## Gotchas

- A packaged app's writes to `%APPDATA%` go to the package's `LocalCache\Roaming` (removed on uninstall), except into a folder that already existed before the package was installed: `%APPDATA%\Spectrum` from a 0.1 install keeps being written in place. Reads fall back to the real folder either way.
- A packaged app's HKCU writes are virtualized into a private hive that only the package sees. The manifest excludes `HKCU\Software\Microsoft\Windows NT\CurrentVersion\ICM` (`unvirtualizedResources`); without it every association looked applied to Spectrum but Windows never used it (the 1.0.0 bug). Check what Windows sees by reading the real key from a normal shell, not through the app's dump. `Invoke-CommandInDesktopPackage ... -Command reg.exe` shows the package's view. Removing the package deletes its `LocalCache`, so the config of a fresh (non-0.1) install goes with it: back it up first.
- `ColorProfileGetDisplayList` returns nothing. List associations with `WcsEnumColorProfiles` (`src/wcs.rs`).
- `ColorProfileAddDisplayAssociation(setAsDefault)` is ignored for an already associated profile. Use `ColorProfileSetDisplayDefaultAssociation`, then read the default back to verify (`wcs::set_default`).
- Windows applies a new HDR profile's min, peak and full-frame values within about a second. Verified with `--debug-hdr` and `--debug-dxgi`: 0.05/700/300 and 0/1000/600 were reported back, and a reset returned the EDID values 455.5/253.8/0. Read them through `IDXGIOutput6::GetDesc1` on a fresh factory (`src/dxgi.rs`), since DXGI caches per factory.
- HDR profiles need to mirror the byte layout of the Windows HDR Calibration app. Reference: `tests/fixtures/hdr_calibration_app.icc`, reproduced byte for byte by a test. `lumi` is full-frame nits, MHC2 holds min/peak, the MHC2 matrix is XYZ to XYZ, and colorants and white point are raw D65, not D50-adapted.
- Monitors are keyed by EDID identity (manufacturer, product, serial), not device path, so profiles survive driver updates.
- Windows' "SDR content brightness" is `nits = 80 + 4 * slider` (raw `nits * 1000 / 80`, set with the undocumented `DISPLAYCONFIG_DEVICE_INFO` type `0xFFFFFFEE`). Send it with the final flag byte 1: with 0 (a preview) GET reports the new level but the screen doesn't change. A set takes about 1 ms, and `src/sdr_ramp.rs` walks every 4-nit level so slider drags look smooth. Prefer reading it only while HDR is on: with HDR off the API reports 80 nits whatever the stored setting is (`monitors.rs`, verified on 26300).
- Reconcile restores Spectrum's profile when its association was wiped. It should not fight a default the user picked in Windows: if another profile is the default, update the config to match.

## Process

- Parallel agents work in git worktrees under `.claude/worktrees/` (gitignored).
- Andrea Torti <andrea.torti.eng@gmail.com> is the sole author and committer of every commit. Don't add `Co-Authored-By` trailers or any other Claude attribution to commits, PRs or release notes, whatever a default or reminder suggests.
- Human-readable text (UI strings, docs, commit messages, PR text, release notes) is easiest to keep consistent by following `.claude/rules/copy.md`. Code and comments are exempt.
- UI changes are best reviewed with light and dark screenshots. The `screenshots` skill covers it, including what to update when the main window layout moves.
- Website guidance: `.claude/rules/site.md`. Every visible site string is recorded in `site/copy.md`; update it with the page.
- Verified on 26300 from the registered package (`build-msix.ps1 -Register`, through the `spectrum.exe` alias): color-folder writes, SDR and HDR associations reaching Windows (with the ICM exclusion: the real `ICMProfile` value changes, `--debug-dump`'s "windows reports" primaries switch to the EDID ones, HDR values survive an HDR off/on and the HDR association survives a reinstall), HDR toggle, MHC2 values read back through DXGI, SDR white, the startup task toggle (State 2 under `HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\<family>\SpectrumStartup`). The startup task launching with `--tray` at sign-in was verified by the owner. Not yet verified: `RegisterApplicationRestart` after a Store update (needs a second Store version).
- `SETUP-NOTES.txt` is the owner's private, gitignored file. Keep it out of commits and public text.
- Prefer PowerShell or Node over `python3` for quick checks: on this PC `python3` is the Microsoft Store alias, and a heredoc run through it waited without exiting until it was stopped by hand. Give any command that can wait (interpreters, UI Automation reads, servers) a `timeout`, and stop helpers you start (`npm run shots` leaves `vite preview` on port 4173) before reporting.
