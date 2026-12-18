# Architectural Decisions

## ADR-001 Architecture approach

Three realistic options were compared. Scores are 1 (poor) to 5 (excellent), my own judgment for this project, not benchmarks.

| Criterion | A: Tauri 2 + Rust + React | B: Python + PySide6 | C: Electron + React + PDF.js |
|---|---|---|---|
| Development complexity | 3 | 5 | 4 |
| Windows 11 integration | 4 | 4 | 4 |
| PDF processing power | 4 (PDFium + lopdf) | 5 (pikepdf/qpdf, PyMuPDF) | 2 (pdf-lib, WASM) |
| Performance | 5 | 3 | 3 |
| Memory use | 5 (system WebView2) | 3 | 1 (bundled Chromium) |
| Debuggability | 3 | 5 | 4 |
| Offline capability | 5 | 5 | 5 |
| Packaging | 4 (small NSIS bundle) | 2 (large, fragile freezing) | 3 (large) |
| Maintainability | 4 | 3 | 3 |
| Dependency licensing | 5 (MIT, Apache, BSD) | 2 (PyMuPDF/MuPDF is AGPL) | 4 |
| Commercial restrictions | none known | AGPL obligations if distributed | none known |
| Glass UI quality | 5 (CSS backdrop-filter) | 2 (Qt styling is limited) | 5 |
| Scalability to hundreds of tools | 5 | 3 | 4 |

**Decision: A.** It gives the strongest premium glass UI, low memory, a small installer, permissive licenses, and a typed boundary that enforces "UI does not process PDFs".

**Main risk:** `lopdf` is lower level than `pikepdf`. N-up and annotation writing need careful low-level work (form XObjects, annotation dictionaries). Mitigation: the `DocumentEditor` trait isolates it, a test-driven approach with output verification, and a documented fallback to add a second backend if a feature proves infeasible.

**Rejected alternative detail:** Option B is faster to start and has the best PDF library, but PyMuPDF is AGPL and Qt cannot match the requested glass visuals without large effort.

## ADR-002 PDF engines

Status: licenses verified in Block 1 (see `LICENSES.md`). `lopdf` limitations are measured in `docs/ENGINE_LIMITATIONS.md`.

| Engine | Role | License |
|---|---|---|
| PDFium (prebuilt binaries from `pdfium-binaries`) | Rendering, text extraction, search | BSD-3-Clause / Apache-2.0 |
| `pdfium-render` crate | Rust binding for PDFium | MIT or Apache-2.0 |
| `lopdf` crate | Structure editing | MIT |

Avoided: MuPDF/PyMuPDF (AGPL), iText (AGPL/commercial), Ghostscript (AGPL). Block 1 verified `lopdf` (MIT, crates.io manifest), the PDFium binary package (its own LICENSE and `licenses/` folder) and `pdfium-render` (crates.io field, MIT OR Apache-2.0, not yet a dependency).

## ADR-003 Storage

SQLite via `rusqlite` with bundled SQLite. Settings and history only. PDFs stay on the filesystem.

## ADR-004 Frontend

React + TypeScript + Vite, plain CSS tokens, Zustand. No CSS framework, so the monochrome rule is enforced by a closed token set and a lint rule rejecting color literals other than black and white.

## ADR-005 No OS-level blur

Windows Mica and Acrylic sample the wallpaper and add hue. The strict black-white rule wins. Glass is produced in-app over a controlled monochrome backdrop.

## ADR-006 Safe output

Every write goes to a temp file next to the destination, is reopened and checked, then renamed. Originals are never opened for writing.

## ADR-007 Name

Pagehog, confirmed by the owner after Block 0. No trademark search was performed (`docs/NAMING.md`).

## ADR-008 Block order

Installer smoke build is pulled forward into Block 3 so packaging problems surface early; the full installer stays in Block 15.

## Open questions

- Word, Excel, PowerPoint to PDF offline: bundling LibreOffice (MPL-2.0, large) versus automating installed Microsoft Office. Decide in Block 12.
- OCR engine: Tesseract (Apache-2.0) with bundled language data. Confirm in Block 11.
- Existing-text editing in PDFs is only partially feasible; scope will be defined in Block 8.

## ADR-009 Cargo workspace with a GUI-free core crate

Date: Block 1. Changes the Block 0 plan, which placed `core`, `engine`, `storage` and `jobs` inside `src-tauri/src/`.

Decision: Rust logic lives in `crates/pagehog-core`; `src-tauri` is a thin shell. Reason: the development environment is Linux and the target is Windows, so as much code as possible must be testable without a GUI toolkit. 59 core tests ran for real, while the Tauri crate could only be type-checked. Consequence: modules will live in `crates/pagehog-core/src/modules/<tool>/`. `CLAUDE.md` and `PROJECT_TREE.md` were updated.

## ADR-010 Undo and redo live in Rust, generic over the model

Replaces the Block 0 idea of a TypeScript `HistoryStack` in `src/state/history/`. One `History<M>` per session, edits are `Edit<M>` objects. Reason: one source of truth, no divergence between organizer and annotations, history stays consistent with the model that the save path uses. Details: `docs/UNDO_REDO.md`.

## ADR-011 Engine abstraction with capabilities, fallback and independent verification

Backends declare per-operation support. The registry routes to the best backend and falls back on parse failures. Output verification asks every engine to open the result and requires agreement. Reason: Block 1 measurements showed lopdf accepts damaged files, strips encryption on save, and produced output PDFium rejected (`docs/ENGINE_LIMITATIONS.md`).

## ADR-012 Multi-document sessions as a core concept

`SessionManager` holds many independent sessions, each with its own model and history. The same file may be open twice. Reason: tabs and independent sessions are a requirement, and retrofitting them later would break every module.

## ADR-013 Fixtures are generated, rendering is verified by an independent engine

`scripts/make_fixtures.py` produces 23 fixtures with a manifest. `tests/pdf_verification/render_check.py` renders them with PDFium (pypdfium2) and checks page counts, sizes and non-blank content. Reason: a generated file is not proof of a correct file.

## ADR-014 Offline check scope

`scripts/check_offline.py` checks the Windows normal and build dependency tree, not the entire lockfile. `Cargo.lock` contains `reqwest` and `hyper` through Tauri's Android and iOS targets and through dev-dependencies only. `deny.toml` bans them for the Windows target.

## ADR-015 WebView2 install mode

`skip` for now because Windows 11 ships the runtime. Revisit in Block 15 (`offlineInstaller` embeds the runtime and is the fully offline option).

## ADR-016 Windows status

No Windows compatibility is claimed until `docs/WINDOWS_TEST_CHECKLIST.md` has been run. See `docs/WINDOWS.md`.

## ADR-017 Theme selection through a root attribute and a stylesheet fallback

`data-theme` on the root element picks dark or light. With no attribute the stylesheet follows `prefers-color-scheme`. The `system` preference simply removes the attribute. Reason: CSP forbids inline scripts, so a first-paint script cannot set the theme, and the CSS fallback means no flash of the wrong theme while settings load. Side effect to remember: the first frame always follows the OS, then switches if the saved preference differs.

## ADR-018 Popovers render in portals with an opaque base

Found by looking at the rendered UI: a glass panel is a stacking context, so a dropdown inside it was painted under the next panel. Dropdown lists and dialogs now render on `document.body`. Glass fills are translucent, so popovers get an opaque `--base` layer beneath them. Rule recorded in `CLAUDE.md`.

## ADR-019 Settings are a validated allow-list in the core crate

Keys and permitted values are defined in `settings.rs`. Unknown keys and invalid values are rejected before anything is written, and a corrupted stored value falls back to its default. Reason: the UI must not be able to put arbitrary data into the database, and a bad row must never break startup.

## ADR-020 Optimistic settings with a rollback, except when there is no backend

The settings store applies a change immediately and adopts the backend's answer. A real rejection rolls back and shows the error. When the backend is unreachable (plain browser preview) the change is kept for the session so the interface stays usable. This is a development convenience and never occurs inside the desktop shell.

## ADR-021 Visual verification in headless Firefox is a stand-in

No WebView2 is available in the Linux development environment. The production build was rendered in Firefox with a mocked backend to catch layout and stacking problems. Firefox is a different engine, so backdrop-filter behavior, font smoothing and DPI scaling are not verified. The Windows checklist covers them.

## ADR-022 Tests assert design rules, not only behavior

Token contrast ratios (7:1, 4.5:1, 3:1) and the monochrome rule are enforced by tests, and the contrast test was verified to fail when a token is weakened.

## ADR-023 Whole-project delivery replaces the block workflow

The owner found the block and `NEXT` process made the project unreliable. Blocks 3 to 7 were built and tested together, then delivered as files. The block rules in the original directive no longer apply; the documentation rules (PROJECT_TREE.md, status, changelog) still do.

## ADR-024 PDFium for rendering and page assembly, lopdf for annotations

PDFium (`pdfium-render` 0.9.7, `pdfium_8125`) renders, searches, merges, reorders, rotates and composes N-up sheets. Annotations are written with lopdf as real annotation dictionaries with hand-built appearance streams, so any viewer shows them. PDFium bindings can be initialised once per process, so the backend is a process-wide singleton.

## ADR-025 Whole-model snapshot edits for the document model

Every page and annotation edit is a `SnapshotEdit` that swaps the entire `DocumentModel`. This keeps one undo history for all edit kinds and is cheap because pages are small references.

## ADR-026 Normalised display-space annotation coordinates

Annotations are stored in 0..1 coordinates of the rotated page, top-left origin, and mapped to PDF user space by `PageGeometry`. They stay correct when the page is rotated or reordered, and the frontend draws them in an SVG whose viewBox is the page in points, so widths and arrow heads match the saved PDF.

## ADR-027 Pointer-event reordering

Tauri's file drop handling disables HTML5 drag and drop in the webview on Windows, so in-page reordering uses pointer events. File drops use the Tauri webview drop event.

## ADR-028 N-up pages are drawn as form XObjects with an explicit box

PDFium bakes a page's rotation into a copied form and reports empty bounds, so N-up uses a box of the displayed size and only the extra rotation.

## ADR-029 Binary IPC for page images

Rendered pages and previews return PNG bytes as a binary IPC response and become object URLs in a bounded cache, avoiding base64 overhead.
