# Changelog

## [Unreleased]

### Complete initial modules (viewer, organizer, annotations, merger, N-up)
- Engine: PDFium backend (`pdfium-render` 0.9.7) with render, search, page assembly and N-up composition; lopdf annotation writer with real annotation dictionaries and appearance streams; shared `model/` layer (annotations, page geometry).
- Modules: `modules/document` (edits, save, extract, render, search), `modules/merger`, `modules/nup`.
- One undo history for page edits and annotations through whole-model snapshot edits.
- IPC: session state, edit, render (binary PNG), search, save, check files, merge, N-up count, preview and run; job events with cancel.
- Frontend: viewer, organizer, annotation, merger and N-up screens; document and open stores; page render cache; pointer-based reordering; password prompts; file dialogs and drag and drop.
- Removed the Block placeholders from navigation and Home. Added Open PDF and clickable recent documents.
- Scripts: `fetch_pdfium.ps1`, `fetch_pdfium_linux.py`. `deny.toml` now allows ISC (libloading). Updated url, cookie and serde_json to clear advisories.
- Tests: 58 Rust unit, 22 new Rust integration, 99 frontend.

### Block 2 — Shell, navigation, theme engine, UI kit
- Theme tokens in `assets/themes/tokens.css`: dark, light, and system-following. Light tertiary text raised to pass the 3:1 rule found by the new contrast test.
- UI kit in `src/ui/`: Button, IconButton, GlassPanel, SegmentedControl, Toggle, Dropdown, Dialog, Tooltip, ProgressBar, ProgressRing, Skeleton, EmptyState, StatusBadge and a 19-icon set. All keyboard operable and labelled.
- App shell: collapsible glass sidebar (auto-collapses below 1100 px), top bar with document tabs and theme cycle button, Home with tool cards and recent documents, planned-tool placeholders, Settings.
- Settings persisted in SQLite through a validated allow-list (`settings.rs`): theme, sidebar collapsed, recent documents limit. New commands `get_settings`, `set_setting`, `list_recent_documents`, `clear_history`.
- Clear history with confirmation dialog; reports what was cleared and states that PDFs and settings are untouched.
- Fixed from visual review: dropdown list was painted under the next panel (moved to a portal with an opaque base), misaligned tool-card badges, drifting recent-list columns, tooltips hugging the sidebar edge, fourth tool card wrapping at 1000 px.
- Tests: 5 new Rust tests, 60 new frontend tests (total 73).
- Reference screenshots in `docs/screenshots/` (Firefox, not WebView2).

### Block 1 — Scaffolding and core services
- Added Cargo workspace: `crates/pagehog-core` (GUI-free) and `src-tauri` (Tauri 2 shell). ADR-009.
- Core: `AppError` with stable codes, data folders, rotating local logs, SQLite with migrations and history clearing.
- Engine abstraction: `PdfBackend`, capabilities, registry with fallback, `LopdfBackend` (inspect with inherited boxes, rotation, encryption and repair flags). Fixed lopdf's silent "encrypted file looks empty" behavior.
- `SafeOutput`: temp file, verification by every engine, atomic rename, source and alias protection, no-clobber by default.
- Unified undo/redo `History<M>` and multi-document `SessionManager<M>`.
- `JobManager` with progress, cancel, concurrency limit and panic isolation.
- Tauri shell: CSP, minimal capabilities, commands for app info, sessions, undo, redo, job cancel.
- React shell: typed IPC client, workspace store, session tabs, status panel, light and dark tokens, bundled Geist.
- Tests: 59 Rust, 13 frontend, 11 script tests, 23 PDFium render checks of generated fixtures.
- Tooling: `make_fixtures.py`, `render_check.py`, `compare_roundtrip.py`, `check_monochrome.py`, `check_offline.py`, `license_audit.py`, `windows_verify.ps1` (unrun), `deny.toml`.
- Documentation: engine limitations (measured), Windows status and checklist, undo/redo, document safety, sessions, license audit.
- Findings: lopdf save strips encryption; lopdf accepts a truncated file that PDFium rejects; documented in `docs/ENGINE_LIMITATIONS.md`.

### Block 0 — Foundations
- Chose provisional name Pagehog after screening 20 candidates (`docs/NAMING.md`).
- Chose architecture: Tauri 2 + Rust + React/TypeScript, PDFium for rendering, lopdf for structure (`docs/DECISIONS.md`).
- Defined the monochrome glass design system (`docs/DESIGN_SYSTEM.md`).
- Defined offline and privacy architecture (`docs/OFFLINE_VERIFICATION.md`).
- Created brand assets: SVG logos, light and dark variants, PNG icons 16 to 1024, `pagehog.ico`, `favicon.ico`.
- Bundled Geist Sans (OFL) for local font loading.
- Added `scripts/generate_brand_assets.py` and `scripts/verify_project_tree.py`.
- Created project documentation set.
