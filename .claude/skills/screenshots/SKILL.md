---
name: screenshots
description: Take or refresh Spectrum's app screenshots for the website and the Microsoft Store, or capture the website itself. Use after any UI, theme or website visual change, or when a picture in site/src/shots or docs/store is stale.
---

# Screenshots

Every app picture is rendered off-screen in light and dark: no window opens, nothing takes focus or draws on the owner's screen, and a running Spectrum is left alone. Nothing here changes a color setting.

## 1. Build

```
cargo build --release
```

The scripts read `target\release\Spectrum.exe` and stop if it is missing.

## 2. Website screenshots

```
# from a PowerShell session at the repo root
.\scripts\render.ps1 [-Theme light|dark|both] [-Out site\src\shots] [-Exe <path>]
cd site; npm run images      # or npm run build, which runs it first
```

- Each picture is one `Spectrum.exe --render <surface> --theme <t> --scale <f> [--frame] --out <file>` call (`src/render.rs`). It builds the window state from `src/showcase.rs` (fixed data from the QD-OLED EDID fixture), runs the window's own layout and `draw` into an off-screen `Canvas` and writes a PNG, the same on any machine and at any display scale. Extend `showcase.rs` when the UI gains state.
- Surfaces: `main` (Advanced open, HDR on), `main-simple` (Advanced collapsed), `gamut`, `profiles`, `hdr` (the HDR section of the main window), `traymenu`, `layout` (JSON).
- `render.ps1` writes, per theme `<t>`, into `site/src/shots`: `main-<t>.png`, `gamut-<t>.png` and `hdr-<t>.png` at 2x (client area; the site draws a CSS title strip), and `traymenu-<t>.png` at 1x. The real tray menu is a Windows popup menu, so `src/ui/traymenu.rs` draws a replica from the same `MenuMonitor` list, measured on the real one. It also writes `site/src/data/layout.json` (main window size, callout targets, HDR crop rows, gamut plot), which `site/src/data/hotspots.ts` turns into the site's fractions.
- `site/scripts/images.mjs` encodes them as lossless WebP and PNG.

When the main window layout changes, nothing needs updating by hand: the HDR crop (`Offscreen::marks` in `src/ui/main_window/mod.rs`) and the site callouts come from `geo()`. Re-run the script, then check the `hdr-*` crops and the site's window section. To point a callout at another control, change `marks()` and `layout_json()` in `src/render.rs`.

## 3. Store screenshots

```
cd site; npm run store-shots [-- --exe <path>]
```

`site/scripts/store-shots.mjs` writes `docs/store/store-<n>-<name>.png` (1920x1080, one set): real renders, some with `--frame` (a Windows 11 frame drawn by `src/ui/frame.rs`), composed with Archivo captions by headless Edge. The captions match the Screenshots section of `packaging/store-listing.md`; change both together.

## 4. Website pages

After `cd site; npm run build`, see the Verify section of `.claude/rules/site.md` (`npm run shots`). Write captures to the scratchpad, and stop the `vite preview` server the script leaves on port 4173.

## 5. Checks worth keeping

- `--render` never creates a window. New screenshot code should draw into a `Canvas` the same way, so nothing from the desktop can end up in a picture.
- Hover, pressed and focus states are off in the renders, so a picture can't pick up a stray highlight.
- To look at a real window instead (layout work, hover states), `--debug-open main-hdr|gamut-showcase|profiles-showcase|traymenu-showcase` opens it on the same showcase data.
- Open each new PNG and look at it before committing: theme, nothing cut off, no clipped text.
