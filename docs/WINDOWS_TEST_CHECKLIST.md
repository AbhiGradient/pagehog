# Windows 11 Test Checklist

Run on a real Windows 11 machine. Record date, machine, and result for each line in `docs/PROJECT_STATUS.md`. A line is not PASS until it has been run.

## Build

- [ ] `cargo test --workspace` passes
- [ ] `npm ci` and `npm test` pass
- [ ] `npm run tauri dev` opens the window with the logo, version and engine list
- [ ] `npm run tauri build` produces an NSIS installer
- [ ] Release build opens without a console window

## Runtime basics

- [ ] Window appears centered at 1280 x 800, cannot shrink below 960 x 600
- [ ] Fonts render as Geist (not a fallback) with no network
- [ ] `%APPDATA%\Pagehog\pagehog.db` and `%LOCALAPPDATA%\Pagehog\logs\` are created
- [ ] Light and dark system themes both display correctly
- [ ] Display scaling 100, 125, 150, 200 percent is readable and unclipped

## Safety on NTFS

- [ ] Output refused when destination is the source (also with different letter case)
- [ ] Output refused when destination is a hard link to the source
- [ ] Existing destination protected by default; replace works only when explicitly allowed
- [ ] Read-only folder and a full disk produce clear errors, no temp leftovers
- [ ] File open in another program (PDF reader) is still readable by Pagehog
- [ ] Path longer than 260 characters, Unicode and spaces in names
- [ ] Folder synced by OneDrive

## Offline

- [ ] Outbound firewall rule for the executable, run the full workflow
- [ ] Wi-Fi and Ethernet disabled, run the full workflow
- [ ] `netstat -ano` shows no connection owned by the process

## Block 2 interface review

- [ ] Home, Settings and a planned-tool view look like `docs/screenshots/` in both themes (screenshots are Firefox, so expect small differences)
- [ ] Theme choices System, Dark and Light work; changing the Windows theme while System is selected updates the app without a restart
- [ ] Chosen theme and sidebar state survive closing and reopening the app
- [ ] Backdrop blur renders and scrolling the content stays smooth
- [ ] Display scaling 100, 125, 150, 200 percent: text readable, nothing clipped, sidebar collapses below about 1100 logical px
- [ ] Dropdown list appears above neighbouring panels, closes on Escape and outside click
- [ ] Dialog: focus enters it, Tab stays inside, Escape closes, focus returns to the Clear history button
- [ ] Tooltips on the collapsed sidebar appear to the right and are not covered
- [ ] Keyboard-only walk through every control with a visible focus ring
- [ ] Windows high-contrast mode behaves acceptably (not designed for yet, record what happens)
- [ ] Clear history removes recent documents and operation records but keeps theme and other settings, and no PDF is touched

## Tools and PDFium

- [ ] `scripts/fetch_pdfium.ps1` runs and reports the recorded checksum
- [ ] `npm run tauri dev` loads `pdfium.dll` (no "engine unavailable" log line)
- [ ] Open a PDF by button, by drop and from Recent
- [ ] Viewer: scroll a 500-page file, zoom, fit modes, thumbnails, search
- [ ] Organizer: drag reorder (pointer), multi-select, rotate, delete, duplicate, extract, insert, undo and redo, save as
- [ ] Annotate: every tool, move, erase, save, then open the result in another viewer and confirm the annotations appear
- [ ] Merge: add by dialog and drop, reorder, unlock an encrypted file, cancel, open result
- [ ] N-up: each preset, rotated pages, preview, create and open the result
- [ ] Saved files never overwrite the source; saving onto the source is refused
