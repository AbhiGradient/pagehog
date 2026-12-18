# Roadmap

The block and `NEXT` protocol was retired by the owner. Blocks 3 to 7 were delivered together. Windows verification is the next gate.

| Block | Title | Goal | Exit criteria |
|---|---|---|---|
| 0 | Foundations (DONE) | Name, architecture, design system, docs, brand assets | Docs consistent with filesystem; assets render |
| 1 | Scaffolding and core services (DONE on Linux, Windows untested) | Workspace, Tauri shell, React shell, engine abstraction, SafeOutput, history, sessions, jobs, storage, logging, CSP, license and offline checks, fixtures and render verification | 59 Rust tests, 13 frontend tests, 11 script tests, 23 render checks pass; **Windows run still required** (`docs/WINDOWS_TEST_CHECKLIST.md`) |
| 2 | Shell and theme (DONE on Linux, Windows untested) | Glass shell, sidebar navigation, light, dark and system themes, UI kit, persisted settings, clear history | 64 Rust tests, 73 frontend tests pass; contrast of all tokens tested; visually reviewed in Firefox; **Windows scaling review at 100, 125, 150, 200 percent still required** |
| 3 | Viewer (DONE on Linux) | PDFium backend, rendering, page cache, thumbnails, zoom, fit, search | Engine tests pass; UI and 1000-page behaviour in a real window still to verify |
| 4 | Merger (DONE on Linux) | Full merger module | Verified by render comparison and hashing of sources |
| 5 | N-up (DONE on Linux) | Grid layouts, paper sizes, ordering, preview | Placement verified by pixel comparison |
| 6 | Organizer (DONE on Linux) | Thumbnail editor with undo/redo | Operations verified by rendering |
| 7 | Annotations (DONE on Linux) | Drawing tools saved as real PDF annotations | Verified by rendering and structure checks; second-viewer check still to do on Windows |
| 8 | Editing basics | Watermark, header/footer, page numbers, crop, resize, add text/image/signature | |
| 9 | Image conversion | Images to PDF and back, text to PDF | |
| 10 | Hygiene | Compression, metadata, passwords | |
| 11 | OCR | Local OCR engine, searchable output | Engine and language data bundled and licensed |
| 12 | Office conversion | Local conversion engine evaluation then implementation | Decision recorded: bundled engine versus Office automation |
| 13 | Advanced | Compare, redact, forms, bookmarks, repair | |
| 14 | Productivity | Batch, presets, favorites, shortcuts, history | |
| 15 | Release | NSIS installer, shortcuts, uninstaller, offline retest on clean machine | Clean Windows 11 VM install works with network disabled |

Order may change when technical dependencies require it. Changes must be recorded in `docs/DECISIONS.md`.

## Carry-over items from Block 1

| Item | Target block |
|---|---|
| Run the Windows checklist on a real Windows 11 machine | before or during Block 2 |
| PDFium backend so verification is independent of lopdf | done |
| Record the pdfium.dll checksum after the first fetch | Windows run |
| Stale `.pagehog-*.tmp` sweep, sharing-violation retry | 4 |
| UI warning for repaired, encrypted and signed inputs | 4 |
| Measure peak memory on very large files | 3 and 4 |
| Run `cargo deny check advisories` | done (clean after updating url, cookie, serde_json) |
| Owner declares the project's own license | any |
| Review the UI in WebView2 on Windows at 100, 125, 150, 200 percent scaling, including backdrop blur performance | with the Windows checklist |
| Toast, slider and context menu components | when a block first needs them |
| Keyboard shortcuts for navigation and theme | Block 14 |
