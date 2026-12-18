# PROJECT_TREE.md — Structural Map and File Registry

Authoritative map of the project, verified by `python scripts/verify_project_tree.py`. Read it before creating, moving or editing any file, and update it after every block. Status labels: IMPLEMENTED, IN PROGRESS, PLANNED, DEPRECATED, REMOVED. Statuses mean "present and verified on Linux", nothing has been verified on Windows.

## 1. Actual tree (complete application, Linux-verified)

Directories with many generated or binary files are collapsed. `node_modules/`, `target/`, `dist/` and `src-tauri/gen/` (Tauri-generated schemas) are build output and not listed.

```text
pagehog/
├── assets/
│   ├── fonts/
│   │   └── geist-sans/
│   │       └── (7 files, see registry)
│   ├── icons/
│   │   └── (22 files, see registry)
│   ├── logos/
│   │   ├── pagehog-logo-dark.png
│   │   ├── pagehog-logo-dark.svg
│   │   ├── pagehog-logo-light.png
│   │   ├── pagehog-logo-light.svg
│   │   ├── pagehog-mark-dark.png
│   │   ├── pagehog-mark-dark.svg
│   │   ├── pagehog-mark-light.png
│   │   └── pagehog-mark-light.svg
│   ├── themes/
│   │   └── tokens.css
│   └── third_party/
│       └── pdfium/
│           ├── licenses/
│           │   └── (18 files, see registry)
│           ├── LICENSE
│           └── VERSION
├── crates/
│   └── pagehog-core/
│       ├── examples/
│       │   ├── engine_probe.rs
│       │   └── roundtrip_probe.rs
│       ├── migrations/
│       │   └── 0001_init.sql
│       ├── src/
│       │   ├── engine/
│       │   │   ├── capabilities.rs
│       │   │   ├── info.rs
│       │   │   ├── lopdf_annotations.rs
│       │   │   ├── lopdf_backend.rs
│       │   │   ├── mod.rs
│       │   │   ├── ops.rs
│       │   │   ├── pdfium_backend.rs
│       │   │   └── registry.rs
│       │   ├── history/
│       │   │   └── mod.rs
│       │   ├── jobs/
│       │   │   └── mod.rs
│       │   ├── model/
│       │   │   ├── annotation.rs
│       │   │   ├── geometry.rs
│       │   │   └── mod.rs
│       │   ├── modules/
│       │   │   ├── document/
│       │   │   │   ├── command.rs
│       │   │   │   ├── mod.rs
│       │   │   │   ├── ops.rs
│       │   │   │   ├── save.rs
│       │   │   │   └── view.rs
│       │   │   ├── merger/
│       │   │   │   └── mod.rs
│       │   │   ├── nup/
│       │   │   │   ├── layout.rs
│       │   │   │   └── mod.rs
│       │   │   └── mod.rs
│       │   ├── session/
│       │   │   ├── mod.rs
│       │   │   └── model.rs
│       │   ├── storage/
│       │   │   └── mod.rs
│       │   ├── error.rs
│       │   ├── lib.rs
│       │   ├── logging.rs
│       │   ├── paths.rs
│       │   ├── safe_output.rs
│       │   └── settings.rs
│       ├── tests/
│       │   ├── common/
│       │   │   └── mod.rs
│       │   ├── engine_fixtures.rs
│       │   ├── engine_registry.rs
│       │   ├── annotations_and_viewer.rs
│       │   ├── pdf_operations.rs
│       │   ├── safe_output.rs
│       │   └── verification_independence.rs
│       └── Cargo.toml
├── docs/
│   ├── screenshots/
│   │   └── (7 files, see registry)
│   ├── DECISIONS.md
│   ├── DEPENDENCY_MAP.md
│   ├── DESIGN_SYSTEM.md
│   ├── DEVELOPMENT_GUIDE.md
│   ├── DOCUMENT_SAFETY.md
│   ├── ENGINE_LIMITATIONS.md
│   ├── FILE_CHANGELOG.md
│   ├── LICENSE_AUDIT.md
│   ├── MODULE_REGISTRY.md
│   ├── NAMING.md
│   ├── OFFLINE_VERIFICATION.md
│   ├── PROJECT_STATUS.md
│   ├── SESSIONS.md
│   ├── UNDO_REDO.md
│   ├── WINDOWS.md
│   └── WINDOWS_TEST_CHECKLIST.md
├── scripts/
│   ├── check_monochrome.py
│   ├── check_offline.py
│   ├── generate_brand_assets.py
│   ├── license_audit.py
│   ├── make_fixtures.py
│   ├── verify_project_tree.py
│   └── windows_verify.ps1
├── src/
│   ├── app/
│   │   ├── views/
│   │   │   ├── HomeView.tsx
│   │   │   └── SettingsView.tsx
│   │   ├── App.tsx
│   │   ├── AppShell.tsx
│   │   ├── Sidebar.tsx
│   │   ├── app.css
│   │   ├── fonts.css
│   │   └── main.tsx
│   ├── features/
│   │   ├── annotate/
│   │   │   ├── AnnotateView.tsx, AnnotationLayer.tsx, AnnotationShape.tsx
│   │   │   ├── annotate.css, geometry.ts, tools.ts
│   │   ├── merger/
│   │   │   ├── MergerView.tsx, mergeList.ts, merger.css
│   │   ├── nup/
│   │   │   ├── NUpView.tsx, NumberField.tsx, nupConfig.ts, nup.css
│   │   ├── organizer/
│   │   │   ├── OrganizerView.tsx, useNear.ts, organizer.css
│   │   ├── pages/
│   │   │   ├── JobStatus.tsx, NoDocument.tsx, PageImage.tsx
│   │   │   ├── renderCache.ts, reorder.ts, useActiveDocument.ts
│   │   ├── viewer/
│   │   │   ├── PageStack.tsx, Thumbnails.tsx, ViewerView.tsx, ZoomControls.tsx
│   │   │   ├── layout.ts, viewer.css
│   │   └── workspace/
│   │       ├── OpenPrompt.tsx
│   │       ├── SessionTabs.tsx
│   │       ├── StatusPanel.tsx
│   │       └── useAppInfo.ts
│   ├── hooks/
│   │   ├── useJob.ts
│   │   └── useReorder.ts
│   ├── services/
│   │   ├── ipc/
│   │   │   ├── client.ts
│   │   │   └── types.ts
│   │   ├── files.ts
│   │   └── jobs.ts
│   ├── state/
│   │   ├── document/
│   │   │   └── documentStore.ts
│   │   ├── open/
│   │   │   └── openStore.ts
│   │   ├── navigation/
│   │   │   └── navigationStore.ts
│   │   ├── settings/
│   │   │   └── settingsStore.ts
│   │   └── workspace/
│   │       └── workspaceStore.ts
│   ├── ui/
│   │   ├── theme/
│   │   │   └── theme.ts
│   │   ├── Button.tsx
│   │   ├── Dialog.tsx
│   │   ├── Dropdown.tsx
│   │   ├── EmptyState.tsx
│   │   ├── GlassPanel.tsx
│   │   ├── Progress.tsx
│   │   ├── SegmentedControl.tsx
│   │   ├── Skeleton.tsx
│   │   ├── StatusBadge.tsx
│   │   ├── Toggle.tsx
│   │   ├── Tooltip.tsx
│   │   ├── cx.ts
│   │   ├── icons.tsx
│   │   ├── index.ts
│   │   └── ui.css
│   └── utils/
│       ├── pageRanges.ts
│       ├── path.ts
│       └── units.ts
├── src-tauri/
│   ├── capabilities/
│   │   └── default.json
│   ├── src/
│   │   ├── commands/
│   │   │   ├── app.rs
│   │   │   ├── documents.rs
│   │   │   ├── jobs.rs
│   │   │   ├── mod.rs
│   │   │   ├── sessions.rs
│   │   │   ├── settings.rs
│   │   │   └── tools.rs
│   │   ├── lib.rs
│   │   ├── main.rs
│   │   └── state.rs
│   ├── resources/
│   │   ├── .gitignore
│   │   └── README.md
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json
│   └── tauri.windows.conf.json
├── tests/
│   ├── fixtures/
│   │   ├── generated/
│   │   │   └── (24 files, see registry)
│   │   └── README.md
│   ├── frontend/
│   │   ├── App.test.tsx
│   │   ├── SessionTabs.test.tsx
│   │   ├── ipcClient.test.ts
│   │   ├── path.test.ts
│   │   ├── settingsStore.test.ts
│   │   ├── theme.test.tsx
│   │   ├── tokensContrast.test.ts
│   │   ├── uiKit.test.tsx
│   │   └── workspaceStore.test.ts
│   ├── pdf_verification/
│   │   ├── compare_roundtrip.py
│   │   └── render_check.py
│   └── scripts/
│       └── test_quality_scripts.py
├── .gitignore
├── .prettierrc.json
├── ARCHITECTURE.md
├── CHANGELOG.md
├── CLAUDE.md
├── Cargo.lock
├── Cargo.toml
├── DEPENDENCIES.md
├── FEATURES.md
├── LICENSES.md
├── PROJECT_TREE.md
├── README.md
├── ROADMAP.md
├── TESTING.md
├── deny.toml
├── eslint.config.js
├── index.html
├── package-lock.json
├── package.json
├── tsconfig.json
└── vite.config.ts
```

## 2. Ownership

| Directory | Owns | New functionality goes here when |
|---|---|---|
| `crates/pagehog-core/src/` | all logic that needs no window | it is PDF, storage, jobs, history, session or safe-output logic |
| `crates/pagehog-core/src/engine/` | backends and routing | it is a reusable PDF operation |
| `crates/pagehog-core/src/modules/<tool>/` (planned) | one tool's logic | it is specific to one tool |
| `crates/pagehog-core/tests/` | Rust integration tests | always with the code |
| `src-tauri/src/commands/` | IPC handlers | the UI must call it |
| `src-tauri/src/state.rs` | service construction | a new shared service is created |
| `src/services/ipc/` | typed IPC | a new command exists |
| `src/state/` | mirrors of backend state | the UI needs reactive backend state |
| `src/ui/` | reusable components, icons, theme engine | two or more features need it |
| `src/features/<area>/` | screens and hooks | it is UI for one area |
| `assets/` | icons, logos, fonts, third-party notices | it is a static resource |
| `tests/` | fixtures, rendering checks, frontend and script tests | verification that is not Rust integration |
| `scripts/` | developer tooling | it is a check or generator |
| `docs/` | technical documentation | it explains a design or status |

New tool checklist: `CLAUDE.md` section 11.

## 3. File registry

| Path | Purpose | Status |
|---|---|---|
| `CLAUDE.md` | Permanent source of truth | IMPLEMENTED |
| `PROJECT_TREE.md` | This structural map | IMPLEMENTED |
| `README.md` | Entry overview | IMPLEMENTED |
| `ARCHITECTURE.md` | Layers, abstractions, data flow | IMPLEMENTED |
| `ROADMAP.md` | Block plan and carry-over items | IMPLEMENTED |
| `CHANGELOG.md` | Block history | IMPLEMENTED |
| `FEATURES.md` | Feature status | IMPLEMENTED |
| `TESTING.md` | Test strategy and current results | IMPLEMENTED |
| `DEPENDENCIES.md` | Exact dependency versions | IMPLEMENTED |
| `LICENSES.md` | License verification and flagged items | IMPLEMENTED |
| `Cargo.toml` | Cargo workspace manifest | IMPLEMENTED |
| `Cargo.lock` | Locked Rust dependency graph (includes Tauri) | IMPLEMENTED |
| `deny.toml` | cargo-deny license, ban and source policy | IMPLEMENTED |
| `package.json` | npm manifest and scripts | IMPLEMENTED |
| `package-lock.json` | Locked npm dependency graph | IMPLEMENTED |
| `index.html` | Vite entry page, no remote resources | IMPLEMENTED |
| `vite.config.ts` | Vite and Vitest configuration | IMPLEMENTED |
| `tsconfig.json` | TypeScript strict configuration | IMPLEMENTED |
| `eslint.config.js` | ESLint flat configuration | IMPLEMENTED |
| `.prettierrc.json` | Prettier settings | IMPLEMENTED |
| `.gitignore` | Git ignore rules | IMPLEMENTED |
| `docs/DECISIONS.md` | Architecture decision records ADR-001 to ADR-016 | IMPLEMENTED |
| `docs/PROJECT_STATUS.md` | Current checkpoint and honest status | IMPLEMENTED |
| `docs/DEVELOPMENT_GUIDE.md` | Developer workflow | IMPLEMENTED |
| `docs/MODULE_REGISTRY.md` | Module responsibilities and status | IMPLEMENTED |
| `docs/DEPENDENCY_MAP.md` | Module relationships (Mermaid) | IMPLEMENTED |
| `docs/FILE_CHANGELOG.md` | File creation, move, delete log | IMPLEMENTED |
| `docs/NAMING.md` | Name candidates and checks | IMPLEMENTED |
| `docs/DESIGN_SYSTEM.md` | Monochrome glass tokens and rules | IMPLEMENTED |
| `docs/OFFLINE_VERIFICATION.md` | Offline and privacy verification | IMPLEMENTED |
| `docs/ENGINE_LIMITATIONS.md` | Measured PDF engine limits and rules | IMPLEMENTED |
| `docs/UNDO_REDO.md` | Unified undo and redo architecture | IMPLEMENTED |
| `docs/DOCUMENT_SAFETY.md` | Safe output rules | IMPLEMENTED |
| `docs/SESSIONS.md` | Multi-document workspace design | IMPLEMENTED |
| `docs/WINDOWS.md` | Windows requirements and test status | IMPLEMENTED |
| `docs/WINDOWS_TEST_CHECKLIST.md` | Manual Windows 11 checklist | IMPLEMENTED |
| `docs/LICENSE_AUDIT.md` | Generated full license inventory | IMPLEMENTED |
| `scripts/generate_brand_assets.py` | Builds logos, icons, ICO files | IMPLEMENTED |
| `scripts/verify_project_tree.py` | Compares this registry to the filesystem | IMPLEMENTED |
| `scripts/make_fixtures.py` | Generates PDF test fixtures and manifest | IMPLEMENTED |
| `scripts/check_monochrome.py` | Enforces black and white only | IMPLEMENTED |
| `scripts/check_offline.py` | Static offline check | IMPLEMENTED |
| `scripts/license_audit.py` | Generates docs/LICENSE_AUDIT.md | IMPLEMENTED |
| `scripts/windows_verify.ps1` | Windows build and test driver (never run) | IMPLEMENTED |
| `assets/logos/pagehog-mark-*.svg` | Symbol, dark and light | IMPLEMENTED |
| `assets/logos/pagehog-mark-*.png` | Symbol raster | IMPLEMENTED |
| `assets/logos/pagehog-logo-*.svg` | Horizontal lockup, text as outlines | IMPLEMENTED |
| `assets/logos/pagehog-logo-*.png` | Lockup raster | IMPLEMENTED |
| `assets/icons/pagehog-icon-*.svg` | App icon sources | IMPLEMENTED |
| `assets/icons/pagehog-icon-*-*.png` | App icon PNGs 16 to 1024 | IMPLEMENTED |
| `assets/icons/pagehog.ico` | Windows application icon | IMPLEMENTED |
| `assets/icons/favicon.ico` | Internal favicon-style icon | IMPLEMENTED |
| `assets/fonts/geist-sans/geist-sans-latin-*-normal.woff*` | Bundled UI font | IMPLEMENTED |
| `assets/fonts/geist-sans/OFL.txt` | Font license | IMPLEMENTED |
| `assets/third_party/pdfium/LICENSE` | PDFium license | IMPLEMENTED |
| `assets/third_party/pdfium/VERSION` | PDFium package version | IMPLEMENTED |
| `assets/third_party/pdfium/licenses/*` | PDFium third-party license texts | IMPLEMENTED |
| `crates/pagehog-core/Cargo.toml` | Core crate manifest | IMPLEMENTED |
| `assets/themes/tokens.css` | Theme tokens: dark, light, system-following; scale and motion | IMPLEMENTED |
| `src/ui/*.tsx` | UI kit components: Button, Dialog, Dropdown, Tooltip, Progress, Toggle, SegmentedControl, Skeleton, EmptyState, StatusBadge, GlassPanel, icons | IMPLEMENTED |
| `src/ui/*.ts` | UI kit exports and class helper | IMPLEMENTED |
| `src/ui/ui.css` | UI kit component styles | IMPLEMENTED |
| `src/ui/theme/theme.ts` | Theme resolution, application and hooks | IMPLEMENTED |
| `src/app/AppShell.tsx` | Window layout: sidebar, top bar, view | IMPLEMENTED |
| `src/app/Sidebar.tsx` | Collapsible navigation | IMPLEMENTED |
| `src/app/views/*` | Home, Settings and planned-tool views | IMPLEMENTED |
| `src/state/settings/settingsStore.ts` | Mirror of persisted settings | IMPLEMENTED |
| `src/state/navigation/navigationStore.ts` | Routes and current view | IMPLEMENTED |
| `src/utils/path.ts` | File name helper | IMPLEMENTED |
| `src/features/workspace/useAppInfo.ts` | Backend info hook | IMPLEMENTED |
| `crates/pagehog-core/src/settings.rs` | Validated settings allow-list | IMPLEMENTED |
| `src-tauri/src/commands/settings.rs` | Settings, recent documents, clear history commands | IMPLEMENTED |
| `docs/screenshots/*.png` | Reference renders (Firefox, not WebView2) | IMPLEMENTED |
| `crates/pagehog-core/migrations/0001_init.sql` | Database schema version 1 | IMPLEMENTED |
| `crates/pagehog-core/src/lib.rs` | Core crate exports | IMPLEMENTED |
| `crates/pagehog-core/src/error.rs` | AppError and DTO | IMPLEMENTED |
| `crates/pagehog-core/src/paths.rs` | Data folders | IMPLEMENTED |
| `crates/pagehog-core/src/logging.rs` | Local rotating logs | IMPLEMENTED |
| `crates/pagehog-core/src/safe_output.rs` | Verified atomic output | IMPLEMENTED |
| `crates/pagehog-core/src/storage/mod.rs` | SQLite access | IMPLEMENTED |
| `crates/pagehog-core/src/engine/mod.rs` | PdfBackend trait and exports | IMPLEMENTED |
| `crates/pagehog-core/src/engine/capabilities.rs` | Operation and Support | IMPLEMENTED |
| `crates/pagehog-core/src/engine/info.rs` | DocumentInfo, PageInfo | IMPLEMENTED |
| `crates/pagehog-core/src/engine/registry.rs` | Backend routing and fallback | IMPLEMENTED |
| `crates/pagehog-core/src/engine/lopdf_backend.rs` | lopdf inspect backend | IMPLEMENTED |
| `crates/pagehog-core/src/history/mod.rs` | Edit, CompositeEdit, History | IMPLEMENTED |
| `crates/pagehog-core/src/session/mod.rs` | SessionManager | IMPLEMENTED |
| `crates/pagehog-core/src/session/model.rs` | DocumentModel | IMPLEMENTED |
| `crates/pagehog-core/src/jobs/mod.rs` | JobManager | IMPLEMENTED |
| `crates/pagehog-core/examples/engine_probe.rs` | Investigation tool: inspect every fixture with lopdf | IMPLEMENTED |
| `crates/pagehog-core/examples/roundtrip_probe.rs` | Investigation tool: lopdf load and save round trip | IMPLEMENTED |
| `crates/pagehog-core/tests/common/mod.rs` | Shared test helpers | IMPLEMENTED |
| `crates/pagehog-core/tests/engine_fixtures.rs` | Fixture behavior tests | IMPLEMENTED |
| `crates/pagehog-core/tests/engine_registry.rs` | Fallback routing tests | IMPLEMENTED |
| `crates/pagehog-core/tests/safe_output.rs` | Document safety tests | IMPLEMENTED |
| `crates/pagehog-core/tests/verification_independence.rs` | Multi-engine verification tests | IMPLEMENTED |
| `src-tauri/Cargo.toml` | Shell crate manifest | IMPLEMENTED |
| `src-tauri/build.rs` | Tauri build script | IMPLEMENTED |
| `src-tauri/tauri.conf.json` | Window, CSP, bundle configuration | IMPLEMENTED |
| `src-tauri/capabilities/default.json` | Minimal permissions | IMPLEMENTED |
| `src-tauri/src/main.rs` | Process entry point | IMPLEMENTED |
| `src-tauri/src/lib.rs` | Builder, state setup, command registration | IMPLEMENTED |
| `src-tauri/src/state.rs` | AppState construction | IMPLEMENTED |
| `src-tauri/src/commands/mod.rs` | Command modules | IMPLEMENTED |
| `src-tauri/src/commands/app.rs` | app_info | IMPLEMENTED |
| `src-tauri/src/commands/sessions.rs` | Session commands | IMPLEMENTED |
| `src-tauri/src/commands/jobs.rs` | cancel_job | IMPLEMENTED |
| `src/app/main.tsx` | React entry | IMPLEMENTED |
| `src/app/App.tsx` | Root component | IMPLEMENTED |
| `src/app/app.css` | Base tokens and layout | IMPLEMENTED |
| `src/app/fonts.css` | Bundled font faces | IMPLEMENTED |
| `src/services/ipc/types.ts` | IPC data types | IMPLEMENTED |
| `src/services/ipc/client.ts` | Typed IPC client | IMPLEMENTED |
| `src/state/workspace/workspaceStore.ts` | Session mirror store | IMPLEMENTED |
| `src/features/workspace/SessionTabs.tsx` | Document tabs | IMPLEMENTED |
| `src/features/workspace/StatusPanel.tsx` | Backend status panel | IMPLEMENTED |
| `tests/fixtures/README.md` | Fixture catalogue | IMPLEMENTED |
| `tests/fixtures/generated/*` | Generated PDF fixtures and manifest | IMPLEMENTED |
| `tests/pdf_verification/render_check.py` | PDFium render verification | IMPLEMENTED |
| `tests/pdf_verification/compare_roundtrip.py` | Round trip render comparison | IMPLEMENTED |
| `tests/frontend/*` | Vitest tests | IMPLEMENTED |
| `tests/scripts/test_quality_scripts.py` | Tests for check scripts | IMPLEMENTED |
| `crates/pagehog-core/src/model/mod.rs` | Neutral shared model layer exports | IMPLEMENTED |
| `crates/pagehog-core/src/model/annotation.rs` | Annotation, AnnotationKind, validation | IMPLEMENTED |
| `crates/pagehog-core/src/model/geometry.rs` | PageGeometry, display and user space mapping, n-up fit matrix | IMPLEMENTED |
| `crates/pagehog-core/src/engine/ops.rs` | Request and result types for engine operations | IMPLEMENTED |
| `crates/pagehog-core/src/engine/pdfium_backend.rs` | PDFium backend: render, search, assemble, compose | IMPLEMENTED |
| `crates/pagehog-core/src/engine/lopdf_annotations.rs` | Real PDF annotation dictionaries and appearance streams | IMPLEMENTED |
| `crates/pagehog-core/src/modules/mod.rs` | Tool modules | IMPLEMENTED |
| `crates/pagehog-core/src/modules/document/mod.rs` | Document editing module exports | IMPLEMENTED |
| `crates/pagehog-core/src/modules/document/ops.rs` | Page and annotation edits on the model | IMPLEMENTED |
| `crates/pagehog-core/src/modules/document/command.rs` | EditCommand, plan_edit, DocumentState | IMPLEMENTED |
| `crates/pagehog-core/src/modules/document/save.rs` | Save and extract pipeline | IMPLEMENTED |
| `crates/pagehog-core/src/modules/document/view.rs` | Page render and text search | IMPLEMENTED |
| `crates/pagehog-core/src/modules/merger/mod.rs` | File checks and merge | IMPLEMENTED |
| `crates/pagehog-core/src/modules/nup/mod.rs` | N-up configuration, run and preview | IMPLEMENTED |
| `crates/pagehog-core/src/modules/nup/layout.rs` | Sheet layout computation | IMPLEMENTED |
| `crates/pagehog-core/tests/pdf_operations.rs` | Merge, organizer and n-up integration tests with render checks | IMPLEMENTED |
| `crates/pagehog-core/tests/annotations_and_viewer.rs` | Annotation, render and search integration tests | IMPLEMENTED |
| `src-tauri/src/commands/documents.rs` | Document state, edit, render, search, save commands | IMPLEMENTED |
| `src-tauri/src/commands/tools.rs` | Merge and n-up commands | IMPLEMENTED |
| `src-tauri/tauri.windows.conf.json` | Bundles pdfium.dll on Windows | IMPLEMENTED |
| `src-tauri/resources/.gitignore` | Keeps the PDFium binary out of version control | IMPLEMENTED |
| `src-tauri/resources/README.md` | Where the PDFium binary goes | IMPLEMENTED |
| `scripts/fetch_pdfium.ps1` | Download pdfium.dll for Windows and print checksums | IMPLEMENTED |
| `scripts/fetch_pdfium_linux.py` | Developer helper: libpdfium.so for Linux tests | IMPLEMENTED |
| `src/services/files.ts` | Open and save dialogs, file drop | IMPLEMENTED |
| `src/services/jobs.ts` | Job tracking over job events | IMPLEMENTED |
| `src/utils/pageRanges.ts` | Page sequence parser | IMPLEMENTED |
| `src/utils/units.ts` | Unit helpers | IMPLEMENTED |
| `src/hooks/useJob.ts` | Job state hook | IMPLEMENTED |
| `src/hooks/useReorder.ts` | Pointer-event reordering with auto-scroll | IMPLEMENTED |
| `src/state/document/documentStore.ts` | Per-session document mirror | IMPLEMENTED |
| `src/state/open/openStore.ts` | Opening files with password prompts | IMPLEMENTED |
| `src/features/workspace/OpenPrompt.tsx` | Password and error dialogs for opening | IMPLEMENTED |
| `src/features/pages/*` | Shared page rendering, cache, reorder maths, job status | IMPLEMENTED |
| `src/features/viewer/*` | Viewer: virtualised pages, zoom, thumbnails, search | IMPLEMENTED |
| `src/features/organizer/*` | Page organizer | IMPLEMENTED |
| `src/features/annotate/*` | Annotation tools | IMPLEMENTED |
| `src/features/merger/*` | Merger | IMPLEMENTED |
| `src/features/nup/*` | N-up | IMPLEMENTED |
| `tests/e2e/*` | End to end tests (Windows) | PLANNED |
| `installer/*` | NSIS resources (Block 15) | PLANNED |

Safe to modify: documentation and scripts (keep this registry in sync). Generated fixtures and brand assets: regenerate with their scripts, never hand-edit. Lockfiles: change only by running the package manager. Planned paths: create only in the block that owns them.

## 4. Dependency relationships

See `docs/DEPENDENCY_MAP.md`. Summary: `features -> state, services, ui`; `commands -> core crate`; inside the core crate `modules -> engine, safe_output, session, jobs, storage`; everything depends on `error`. Tools never depend on each other and never call lopdf or PDFium directly.
