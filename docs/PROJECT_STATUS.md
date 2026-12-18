# Project Status

- Milestone: M3 — all initial modules implemented, verified on Linux, **not on Windows**
- Date: 2026-12-16
- Process: whole-project delivery (block system retired by the owner)

## Verified on Linux

| Item | Evidence |
|---|---|
| Core, engine, storage, history, sessions, jobs, model geometry, n-up layout, page and annotation edits | 58 Rust unit tests |
| Merge: visual identity with sources, sources unchanged by hash, corrupt file named, overwrite and source-overwrite refused, encrypted input with password | `tests/pdf_operations.rs` |
| Organizer: reorder, delete, duplicate, rotate and extract verified by rendering, insert from another PDF, encrypted save, 2000-page reorder | `tests/pdf_operations.rs` |
| N-up: 2, 4, 6, 8, 9, 16 and custom grids on A4, rotated, mixed-size, inherited-rotation and inherited-box files, verified by rendering at pixel level | `tests/pdf_operations.rs` |
| Annotations: every kind renders inside its box on rotated pages, appended to existing annotations, correct page after reorder, white and low-opacity change pixels | `tests/annotations_and_viewer.rs` |
| Viewer engine: render sizes, bad requests, search rectangles cover the text and follow rotation | `tests/annotations_and_viewer.rs` |
| Frontend | 99 Vitest tests; `tsc`, ESLint, Prettier and the production build pass |
| Rust gates | `cargo fmt`, `cargo clippy --all-targets -D warnings`, `cargo deny check` (advisories, bans, licenses, sources) pass |
| Rules | `check_monochrome.py`, `check_offline.py`, `verify_project_tree.py` pass |

PDF tests need `PAGEHOG_PDFIUM_DIR` pointing at a PDFium library (see `TESTING.md`). The Linux library used here was the one inside the pypdfium2 wheel (build 8149); the Windows DLL pinned for the app is chromium/8125.

## NOT verified

- **Anything on Windows**, including the Tauri window, WebView2, IPC at runtime, the CSP, `pdfium.dll` loading and bundling, and the installer.
- The new screens have never been rendered or clicked in a real window. Their logic helpers are unit-tested; pointer dragging, canvas-free SVG drawing, scrolling virtualisation and the preview flow are untested at runtime.
- No checksum of `pdfium.dll` is pinned yet. `scripts/fetch_pdfium.ps1` prints it; record it in `DEPENDENCIES.md` after the first run.
- Peak memory and speed on very large files beyond the 2000-page reorder test.
- Display scaling, high-contrast mode, screen reader use.

## Known limitations

- Text selection and copy are not implemented. Search works.
- Annotation colours are black and white only (monochrome rule). Annotation text uses Helvetica with WinAnsi characters only.
- The highlighter is a multiply-blended rectangle, not a text-snapping highlight.
- Annotating an encrypted file saves the output without encryption.
- N-up does not carry annotations from the source pages into sheets.
- Text annotations cannot be resized or edited after creation; delete and recreate.
- A session marked saved after "Save as" can race with a very quick further edit.
- Custom N-up presets are not stored in the database yet.

## Owner decisions needed

1. Run the Windows checklist and report results.
2. Declare a license for Pagehog itself, or confirm it stays private.
3. WebView2 install mode for the installer.

## Resume

Read `CLAUDE.md`, `PROJECT_TREE.md`, this file, `ARCHITECTURE.md`, `ROADMAP.md`. Run `python scripts/verify_project_tree.py`.
