# Testing Spectrum

Read this before testing on the owner's machine or using the `--debug-*` switches.

## What to reach for

Prefer unit tests (`tests/core.rs`, in-module tests) and the headless `--debug-*` switches over driving the
UI: the switches go through the same dispatch path the windows use, and they are repeatable. Scripted
clicking, typing or dragging is flaky and takes over the owner's screen, though it's fine for exploring.
Opening windows to look at them is normal.

The exe is GUI-subsystem, so a plain call prints nothing. Capture output with:

```
Start-Process -Wait -WindowStyle Hidden target\release\Spectrum.exe -ArgumentList '--debug-dump','--out',"$env:TEMP\dump.txt"
```

## Switches

Each takes `--out <file>`; monitor numbers are the 1-based numbers in the UI.

- `--debug-dump [--json]`: monitors, EDID keys, defaults, associations. Read-only. `site/src/data/monitor.json`
  comes from `--json`.
- `--debug-edid <n>`: the "Read from monitor" flow. Writes a profile into the color folder.
- `--debug-sdr <n> <option-index>`, `--debug-hdr <n> <min>,<peak>,<full>,<sat>`, `--debug-hdr-reset <n>`,
  `--debug-hdr-toggle <n> on|off`, `--debug-autostart on|off`, `--debug-sdr-white <n> [nits]`,
  `--debug-delete-profile <file name>`, `--debug-remove-all`: the matching UI actions, headless. They change
  real settings (delete only files you created for the test). `--debug-autostart` needs the package.
- `--debug-dxgi <n>`: the luminance, primaries and color space Windows reports. Read-only.
- `--debug-wipe <n>` removes Spectrum's associations (as a driver update would); `--debug-reconcile` runs
  reconcile once.
- `--debug-tray-cmd <id>`: runs a tray menu command in the running instance.
- `--render <surface> --theme light|dark --scale <f> [--frame]`: off-screen screenshots, see the
  `screenshots` skill. `--debug-open main|main-hdr|gamut|profiles|traymenu|gamut-showcase|profiles-showcase|traymenu-showcase`
  and `--debug-scale` open the real windows. `--render`, `main-hdr` and `*-showcase` use the fixed data in
  `src/showcase.rs`.
- `examples/sysprobe.rs` is a read-only probe.

## The owner's color settings

Before changing them (default profile, associations, HDR state, SDR content brightness), take a
`--debug-dump` and plan to put them back; ask first if the change isn't part of the task. The recipe: dump,
run the switch with `--out`, dump again and compare, restore with the matching switch (for example
`--debug-sdr-white 1 <original nits>`), and confirm a final dump matches the first. HDR toggles flash the
screen.

## The packaged build

Most bugs that matter only show in the package ([windows](windows.md)). Register it with
`packaging\build-msix.ps1 -Register` (Developer Mode; it removes an installed Spectrum first, `LocalCache`
included) and run the switches through the `spectrum.exe` alias, which starts them in the package. Check
associations in the real registry from a normal shell, not through the dump:
`HKCU:\Software\Microsoft\Windows NT\CurrentVersion\ICM\ProfileAssociations\Display\{4d36e96e-e325-11ce-bfc1-08002be10318}\<nnnn>`,
value `ICMProfile` (the default is last).

To try the exact package CI built: download the `Spectrum-msix` artifact, unzip the `.msix` (a zip) and
`Add-AppxPackage -Register` its `AppxManifest.xml`. An unsigned `.msix` doesn't install directly.

## Verified on 26300 (registered package, without `unvirtualizedResources`)

Associations made through the helper reach Windows: picking a profile changes the real `ICMProfile`
default, reconcile restores SDR and HDR associations after `--debug-wipe`, and an HDR profile's values read
back through DXGI survive an HDR off/on. Also verified: color folder writes, the HDR toggle, SDR content
brightness, the startup task toggle (State 2 under `HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\<family>\SpectrumStartup`),
and the task starting `--tray` at sign-in (by the owner). Not yet verified: `RegisterApplicationRestart`
after a Store update, which needs a second Store version.
