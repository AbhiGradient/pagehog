# Pagehog

A premium, fully offline PDF toolbox for Windows 11. Black and white only, glass surfaces, no network, no accounts.

## Status

Viewer, page organizer, annotations, merger and N-up are implemented on top of the shell and core services. Verified on Linux with real PDF rendering checks. **Not yet built or run on Windows.** See `docs/PROJECT_STATUS.md` and `docs/WINDOWS.md`.

## Setup

1. Install Node, Rust and the Tauri prerequisites.
2. `npm install`
3. Windows: `powershell -File scripts/fetch_pdfium.ps1`. Linux: `python scripts/fetch_pdfium_linux.py`.
4. `npm run tauri dev`

## Planned tools

Editing, conversion, OCR, compression, protection and redaction. See `ROADMAP.md` and `FEATURES.md`.
