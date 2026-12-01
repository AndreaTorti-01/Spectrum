# Microsoft Store submission

Text and answers for Partner Center, section by section. Paste the quoted blocks as they are. Keep this file in step with the app: the certification notes and the description describe real behavior.

## Product identity

Copy these from Partner Center › Product management › Product identity:

- Name `AndreaTorti.SpectrumMonitorColorProfilesManager`, Publisher `CN=B880C85A-4B59-4AFD-808C-E957442C4354`, PublisherDisplayName `Andrea Torti`: in `$identity` at the top of `packaging/build-msix.ps1`.
- Store ID `9PL7WV4HWZ0D`: `STORE_ID` in `site/src/data/site.ts` and the README badge link.

## Pricing and availability

- Markets: all.
- Audience: Private audience for 1.0.0 (your account and testers), Public from the next submission.
- Discoverability: make it available and discoverable.
- Schedule: as soon as possible.
- Base price: Free. No free trial, no sale.

## Properties

- Category: Utilities + tools. Subcategory: none. Secondary category: Personalization.
- Personal information: No.
- Privacy policy URL: https://github.com/AndreaTorti-01/Spectrum/blob/main/PRIVACY.md
- Website: https://andreatorti-01.github.io/Spectrum/
- Support contact: https://github.com/AndreaTorti-01/Spectrum/issues
- Product declarations: leave "accessibility tested" unticked. Untick backup of app data to OneDrive (the profiles belong to this PC's monitors).
- System requirements: none.

## Age ratings

IARC questionnaire. Category: app (utility). Answer No to every question: no user-generated content, no chat, no sharing of location or personal data, no purchases, no gambling, no violence.

## Packages

- `Spectrum-X.Y.Z.msix` from the `Spectrum-msix` artifact of the Release run. It is unsigned; the Store signs it.
- Version `X.Y.Z.0`. Device family: Windows 10/11 Desktop only.

## Store listing (English)

Description, short description, product features and screenshot captions are the owner's wording; paste them as they are.

Product name: Spectrum: Monitor Color Profiles Manager

Description:

> Your monitor can already report to Windows which colors it can show: Spectrum helps you save it as a color profile. Spectrum also allows you to change your color profile with just one click, right from your system tray. With Spectrum you can easily toggle and tune HDR too.
>
> The compare gamuts view lets you easily compare gamuts of your installed color profiles against six reference ones: sRGB, Display P3, Adobe RGB, ProPhoto RGB, Rec. 2020 and DCI-P3.
>
> Spectrum makes no network connections and collects no data.
>
> Free and open source.

Short description:

> Easily manage color profiles and tune HDR with Spectrum

Product features:

- Build an ICC profile from the monitor's EDID
- Switch color profile from the tray
- Finetune HDR calibration settings, including black level, peak and full-frame brightness and saturation.
- Set SDR content brightness in HDR, in nits
- Compare gamuts of your color profiles

Search terms (7 at most): color profile, ICC, HDR calibration, EDID, monitor, gamut, display


App tile icon: `target/store-tile.png` (300 × 300, written by `cargo build`).

Copyright and trademark info: © 2026 Andrea Torti. MIT License.

## What's new

Per-version text for "What's new in this version" is in `docs/store-updates.md`.

## Screenshots

PNG, 1920 × 1080, in `docs/store/`, one set. The first shows light and dark on either side of a diagonal; the others alternate light and dark. Paste each caption into the screenshot's caption field; it matches the line drawn in the image (the owner's wording). Re-render with `cd site; npm run store-shots` (needs `target\release\Spectrum.exe`, or pass `-- --exe <path>`).

- `store-1-main.png`: Easily manage color profiles and HDR
- `store-2-tray.png`: Switch color profiles from the tray menu
- `store-3-gamut.png`: Visually compare your profiles
- `store-4-profiles.png`: View and manage all the installed profiles
- `store-5-hdr.png`: Finely tune HDR

## Submission options

Publishing hold: "Don't publish this submission until I select Publish now".

Restricted capability `runFullTrust`, justification:

> Spectrum is a Win32 desktop tray app. It needs full trust to write ICC and MHC2 color profiles to the Windows color folder, to set per-user display profile associations through the Windows Color System API (ColorProfileAddDisplayAssociation, ColorProfileSetDisplayDefaultAssociation), and to read and set HDR state and SDR white level through DisplayConfig. These APIs are not available to a partial-trust app.

Restricted capability `unvirtualizedResources`, justification:

> Windows stores per-user display profile associations under HKEY_CURRENT_USER\Software\Microsoft\Windows NT\CurrentVersion\ICM. Spectrum excludes only that key from registry write virtualization, so the associations it sets reach the Windows Color System and the profiles are applied to the monitor. Without the exclusion the writes land in the package's private registry and Windows never sees them.

Notes for certification:

> No account, sign-in or network connection is needed.
> Spectrum starts in the notification area. Click its tray icon to open the main window; right-click it for the profile menu.
> Nothing in Windows changes until the user acts: picking a profile in the dropdown or tray menu, clicking Read from monitor, or moving an HDR slider.
> To undo every change: main window > Manage profiles > Remove all Spectrum profiles (two clicks). This removes Spectrum's profiles and associations so Windows uses its own defaults.
> Works on any monitor. The HDR section appears only on a display that supports HDR, and it is disabled until HDR is turned on.
> Start with Windows is off by default and uses the package's startup task.
