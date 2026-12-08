# Spectrum

Rust Windows tray app that builds ICC and HDR (MHC2) profiles from a monitor's EDID and applies them per monitor. Library in `src/lib.rs`, thin CLI shell in `src/main.rs`. The website is in `site/` (Vite + TypeScript). Distributed through the Microsoft Store as an MSIX package (`packaging/`); the Store signs it.

Owner: Andrea Torti (MIT). Repo `https://github.com/AndreaTorti-01/Spectrum`, site `https://andreatorti-01.github.io/Spectrum/`. The README is only the name and the site link.

## Read when

- Changing what Spectrum does to Windows (profiles, associations, HDR, reconcile): `.claude/docs/how-it-works.md`.
- Touching `src/wcs*.rs`, `src/monitors.rs`, `src/dxgi.rs`, `src/autostart.rs` or `packaging/`: `.claude/docs/windows.md`.
- Testing, the `--debug-*` switches, or anything on the owner's machine: `.claude/docs/testing.md`.
- Screenshots (app, website, Store): the `screenshots` skill. Shipping a version or redeploying the site: the `release` skill.
- Store listing text, justifications and certification notes: `packaging/store-listing.md`; per-version "What's new": `docs/store-updates.md`.
- Text for people and the website: `.claude/rules/copy.md` and `.claude/rules/site.md` (they load with the files they cover); every visible site string is in `site/copy.md`.

## Commands

Run in PowerShell. `%USERPROFILE%\.cargo\bin` may not be on PATH in a fresh shell, so prepend it.

```
rustup default stable-x86_64-pc-windows-gnu    # once; GNU target, no Visual Studio
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release                          # also writes target\spectrum.ico, target\msix-assets, target\store-tile.png
powershell -ExecutionPolicy Bypass -File packaging\build-msix.ps1 [-Register]   # Windows SDK; target\Spectrum-X.Y.Z.msix, or -Register installs the layout (Developer Mode)
cd site; npm ci; npm run build                 # Node 22+; also: dev, preview (127.0.0.1:4173), images, shots, store-shots
```

CI (`.github/workflows/ci.yml`) runs the cargo checks, then builds the MSIX package. Branches: `dev` collects work, `main` gets release merges, `legacy` is the frozen 0.1 line with the Inno installer (don't push to it).

## Hard rules

- The only dependency is `windows-sys`, and `build.rs` is dependency-free too (it writes the `.rsrc` COFF object itself). Keep it that way unless there's a strong reason: it keeps builds small and the GNU toolchain enough.
- UI is custom-drawn GDI in `src/ui/`. Extend that rather than using comctl controls, which would not match the theme. Build layouts from the tokens in `src/ui/design.rs` and draw with `src/ui/widgets/`, so the windows stay consistent.
- Everything is per-user. Avoid anything that needs admin; it would break the zero-prompt install.
- The app theme follows the Windows setting. `--theme light|dark` is for screenshots.
- The MSIX package installs and removes the app; the exe never installs itself.
- Store policy: change nothing in Windows until the user acts (no first-run setup), and keep "Remove all Spectrum profiles" working, since an MSIX uninstall can't run code. The Store refuses `unvirtualizedResources`; the manifest declares only `runFullTrust`.
- Release profile is `panic = "abort"`. A panic or a `RefCell` double borrow kills the tray app. Release borrows before calling back into Win32.

## Process

- Andrea Torti <andrea.torti.eng@gmail.com> is the sole author and committer of every commit. No `Co-Authored-By` trailers or other Claude attribution in commits, PRs, release notes or files.
- Files hold current facts only; history lives in git.
- Parallel agents work in git worktrees under `.claude/worktrees/` (gitignored).
- UI changes are best reviewed with light and dark screenshots.
- `SETUP-NOTES.txt` is the owner's private, gitignored file. Keep it out of commits and public text.
- Prefer PowerShell or Node over `python3`: here `python3` is the Microsoft Store alias, and a heredoc run through it hangs. Give any command that can wait (interpreters, servers) a `timeout`, and stop helpers you start (`npm run shots` leaves `vite preview` on port 4173) before reporting.
