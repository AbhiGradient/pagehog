# CLAUDE.md — Pagehog Source of Truth

> Read this file first, then `PROJECT_TREE.md`, `docs/PROJECT_STATUS.md`, `ARCHITECTURE.md`, `ROADMAP.md`. **Read `PROJECT_TREE.md` before making any code change.** If documentation and the actual files disagree, the actual files win and the documentation must be corrected.

## 1. Product

| Item | Value |
|---|---|
| Name | **Pagehog** (confirmed by the owner after Block 0; no trademark search done, see `docs/NAMING.md`) |
| Type | Local, offline Windows 11 desktop PDF suite, personal use |
| Owner | Abhishek Sapkale |
| Purpose | Merge, N-up, reorganize, annotate PDFs first; edit, convert, OCR, compress, protect, redact later |
| Vision | Paid-product-quality, Apple-grade, strictly black-and-white glass interface over a modular PDF toolbox that never touches the network |

**Out of scope, permanently:** website, web app, cloud backend, server, hosting, accounts, subscriptions, SEO, browser-based editor, telemetry, analytics, any online dependency at runtime.

## 2. Current state

- Milestone: **M3 — All initial modules implemented and verified on Linux, not yet on Windows**
- Implemented: viewer, page organizer, annotations, merger, N-up, on top of the Block 0-2 shell
- Windows status: **nothing has been built or run on Windows.** Never claim Windows compatibility before `docs/WINDOWS_TEST_CHECKLIST.md` has been run. The PDFium DLL must be fetched with `scripts/fetch_pdfium.ps1` before a Windows build. See `docs/WINDOWS.md`.
- Development process: the owner replaced the block and `NEXT` workflow with whole-project delivery. Build, test, then deliver all changed files. Details: `docs/PROJECT_STATUS.md`
- Next work: Windows verification, then the roadmap items after the initial modules (`ROADMAP.md`)

## 3. Technology stack (decided, `docs/DECISIONS.md`)

| Layer | Choice | Pinned in |
|---|---|---|
| Shell | Tauri 2 (`tauri` 2.12.5), WebView2 on Windows 11 | `Cargo.lock` |
| Language | Rust 2024 edition, `rust-version` 1.90 | `Cargo.toml` |
| Frontend | React 19, TypeScript 6, Vite 8, plain CSS tokens, Zustand 5 | `package-lock.json` |
| Structure engine | `lopdf` 0.47.0 (MIT), behind the engine abstraction | `Cargo.lock` |
| Rendering and page assembly engine | PDFium via `pdfium-render` 0.9.7 (features `pdfium_8125`, `thread_safe`, no default features). Binary: bblanchon/pdfium-binaries chromium/8125, fetched by script, not committed | `DEPENDENCIES.md` |
| Database | SQLite via `rusqlite` 0.41.1 (bundled SQLite 3.54.1) | `Cargo.lock` |
| Background work | `tokio` runtime inside `JobManager` | `Cargo.lock` |
| Font | Geist Sans 5.3.0 package, SIL OFL 1.1, bundled | `assets/fonts/geist-sans/` |
| Tests | `cargo test` with PDFium render comparison, Vitest, Python `unittest`, later Playwright over `tauri-driver` | `TESTING.md` |
| Packaging | Tauri bundler, NSIS (configured, not yet built) | `src-tauri/tauri.conf.json` |

Exact versions and licenses: `DEPENDENCIES.md`, `LICENSES.md`, generated `docs/LICENSE_AUDIT.md`.

## 4. Architecture rules

1. The UI never processes PDFs. It sends typed commands over IPC (`src/services/ipc/`).
2. All PDF operations go through the engine abstraction (`crates/pagehog-core/src/engine/`). Modules never call `lopdf` or PDFium directly. Backends declare per-operation capabilities and the registry falls back between them.
3. Long operations run as jobs (`crates/pagehog-core/src/jobs/`), report progress, support cancel, never block the UI.
4. **One undo/redo system**, in Rust, generic over the document model (`history/`, `docs/UNDO_REDO.md`). Features never keep their own history.
5. **Every PDF write uses `SafeOutput`** (`safe_output.rs`, `docs/DOCUMENT_SAFETY.md`): temp file, verify by reopening, atomic rename, never touch a source.
6. **The workspace is multi-document from day one** (`session/`, `docs/SESSIONS.md`). Each open document is a session with its own model and history. Never store document state in globals.
7. Each tool is a module: logic in `crates/pagehog-core/src/modules/<tool>/`, IPC in `src-tauri/src/commands/<tool>.rs`, UI in `src/features/<tool>/`, tests in the matching test roots.
8. Dependency direction: `features -> ui, state, services`; `commands -> core crate`; inside the core crate `modules -> engine, model, jobs, storage, session, history, safe_output -> error, paths`. `engine` and `model` are neutral shared layers (the engine uses `model` types such as annotations and page geometry). No cycles. Tools never depend on each other.
9. The core crate (`pagehog-core`) has no Tauri dependency, so it is testable without a GUI.
10. Check and update `PROJECT_TREE.md` for every new, moved or removed file.
11. UI rules (Block 2): components live in `src/ui/` and use tokens only. Anything that pops out of a glass panel (dropdown lists, dialogs, menus) is rendered in a portal with an opaque base layer under its glass fill. User preferences go through the allow-list in `crates/pagehog-core/src/settings.rs`, never straight into the database.

## 5. Strict monochrome rule

Only `#000000`, `#FFFFFF`, and opacity, blur, gradient and shadow variations of those. No hue, no grey hex, no named colours. Status is shown with shape, weight, text and pattern. Enforced by `scripts/check_monochrome.py` (also scans SVG assets). The content of a user's PDF is rendered as-is and is not theme-controlled. Tokens: `docs/DESIGN_SYSTEM.md`.

## 6. Offline and privacy rules

- No runtime network access. No remote fonts, scripts, styles, images, updaters or crash reporters.
- Tauri CSP is `default-src 'self'` with IPC only (`src-tauri/tauri.conf.json`). Capabilities grant only `core:default`.
- `deny.toml` bans network crates and `scripts/check_offline.py` scans sources and the Windows runtime dependency tree. Run both before each block is closed.
- Verification procedure and limits (WebView2 is Microsoft code): `docs/OFFLINE_VERIFICATION.md`.

## 7. Local data layout (Windows)

| Purpose | Path |
|---|---|
| Database | `%APPDATA%\Pagehog\pagehog.db` |
| Logs | `%LOCALAPPDATA%\Pagehog\logs\` (daily rotation, 14 files kept, local only, no document content logged) |
| Temp work | `%LOCALAPPDATA%\Pagehog\tmp\` (cleared at startup) |
| Render cache | `%LOCALAPPDATA%\Pagehog\cache\` |

On Linux the same layout is rooted under the XDG data directories (used by tests). PDFs stay wherever the user keeps them.

## 8. Database (implemented, schema version 1)

`crates/pagehog-core/migrations/0001_init.sql`: `settings`, `recent_documents`, `operations`, `nup_presets`, `annotation_prefs`. Migrations are applied in order using `PRAGMA user_version`. `clear_history()` empties `recent_documents` and `operations` only, never settings and never user PDFs.

## 9. Feature status

| Feature | Status |
|---|---|
| Brand identity, shell, themes, UI kit, settings, storage, jobs, undo/redo, sessions, SafeOutput | Done, Linux-tested |
| Viewer: virtualised pages, zoom, fit width and page, thumbnails, page jump, text search with highlights | Done, Linux-tested (engine), UI never run in WebView2 |
| Organizer: select, pointer-drag reorder, rotate, delete, duplicate, extract, insert from another PDF, undo/redo, save as | Done, Linux-tested (engine and helpers), UI never run in WebView2 |
| Annotations: pen, highlighter (rectangle), eraser, line, arrow, rectangle, circle, text, select and move, delete, colour, width, opacity, undo/redo, save into the PDF as real annotations | Done, Linux-tested (engine), UI never run in WebView2 |
| Merger: add by dialog or drop, reorder, remove, clear, password unlock, progress, cancel, open result | Done, Linux-tested (engine) |
| N-up: 2, 4, 6, 8, 9, 16 and custom grids, paper, orientation, margins, gutters, order, direction, custom page order, borders, live preview | Done, Linux-tested (engine) |
| Editing, conversion, OCR, compression, protection, redaction | Planned (`ROADMAP.md`) |
| Installer | Planned |

Known limitations: `docs/ENGINE_LIMITATIONS.md` and `docs/PROJECT_STATUS.md`.

## 10. Coding standards

- Rust: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, no `unwrap()` outside tests (documented lock-poison `expect` in `jobs` is the only exception), one `AppError` enum, no `unsafe`.
- TypeScript: `strict`, no `any`, ESLint and Prettier, small files.
- Per owner preference, new code carries no explanatory comments. Names carry the meaning; reasoning goes in `docs/DECISIONS.md`.
- No placeholders presented as features. Never claim a feature works until a test proves it. For PDF output, verify by rendering or reopening, not only by checking that a file exists.
- When modifying a file, deliver its complete updated contents unless a patch is clearly safer.

## 11. How to add a new tool module

1. Add rows to `ROADMAP.md`, `FEATURES.md`, `docs/MODULE_REGISTRY.md`.
2. Add any missing shared PDF operation to the engine abstraction (new capability, trait method, backend implementation, fallback test). Do not implement it inside the tool.
3. Create `crates/pagehog-core/src/modules/<tool>/` with its service. Writes go through `SafeOutput`, long work through `JobManager`, edits through `Edit<M>`.
4. Add `src-tauri/src/commands/<tool>.rs`, register it in `commands/mod.rs` and `src/lib.rs`.
5. Add `src/features/<tool>/` using only `src/ui/` components and the IPC client.
6. Tests: core crate tests with real fixtures and render verification, frontend tests, E2E later.
7. Update `PROJECT_TREE.md`, `docs/MODULE_REGISTRY.md`, `docs/DEPENDENCY_MAP.md`, `FEATURES.md`, `CHANGELOG.md`, `docs/FILE_CHANGELOG.md`, `docs/PROJECT_STATUS.md`.

## 12. Delivery workflow

The owner dropped the block system and the `NEXT` protocol. Analyse, build and test the complete change first, run the quality gates, then deliver every new and changed file with its exact relative path. Keep prose short. Bug reports are fixed before new work.

## 13. Owner-mandated engineering requirements (added after Block 0)

| # | Requirement | Where it lives |
|---|---|---|
| 1 | Do not assume lopdf is sufficient. Investigate limits, keep a swappable engine abstraction | `docs/ENGINE_LIMITATIONS.md`, `engine/` |
| 2 | Verify licenses of everything from authoritative sources, record versions, flag uncertainty | `LICENSES.md`, `DEPENDENCIES.md`, `docs/LICENSE_AUDIT.md`, `deny.toml` |
| 3 | Windows-first: document Windows needs, never claim Windows compatibility untested | `docs/WINDOWS.md`, `docs/WINDOWS_TEST_CHECKLIST.md` |
| 4 | One consistent undo/redo architecture before organizer and annotations | `docs/UNDO_REDO.md`, `history/` |
| 5 | Preserve originals, temp output, integrity checks, reopen and verify, never silently overwrite | `docs/DOCUMENT_SAFETY.md`, `safe_output.rs` |
| 6 | PDF tests: unusual sizes, rotation, mixed sizes, encryption, fonts, large, malformed, annotation rendering; verify real rendering | `TESTING.md`, `tests/fixtures/`, `tests/pdf_verification/` |
| 7 | Fully usable offline after installation, verify runtime assets are local | `docs/OFFLINE_VERIFICATION.md`, `scripts/check_offline.py` |
| 8 | Read CLAUDE.md, PROJECT_TREE.md, PROJECT_STATUS.md, ARCHITECTURE.md before each change; update all docs and the tree after each change | this file |
| 9 | Deliver complete, tested changes with exact file paths (the block limit was retired) | section 12 |
| 10 | Multi-document workspace, tabs, independent sessions | `docs/SESSIONS.md`, `session/` |

## 14. Resuming in a new conversation

1. Read this file, `PROJECT_TREE.md`, `docs/PROJECT_STATUS.md`, `ARCHITECTURE.md`, `ROADMAP.md`.
2. Run `python scripts/verify_project_tree.py` and the checks listed in `TESTING.md`.
3. Report discrepancies before writing code. Do not blindly recreate or delete files.
4. Resume from "Next work" in section 2. For PDF tests set `PAGEHOG_PDFIUM_DIR` to a folder holding the PDFium library (`scripts/fetch_pdfium_linux.py` on Linux, `scripts/fetch_pdfium.ps1` on Windows).
