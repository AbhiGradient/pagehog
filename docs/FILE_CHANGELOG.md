# File Changelog

| Date | Event | Path | Note |
|---|---|---|---|
| 2026-11-04 | created | all files listed in `PROJECT_TREE.md` | Block 0 |
| 2026-11-05 | created | `Cargo.toml`, `Cargo.lock`, `deny.toml`, `package.json`, `package-lock.json`, `index.html`, `vite.config.ts`, `tsconfig.json`, `eslint.config.js`, `.prettierrc.json`, `.gitignore` | Block 1 |
| 2026-11-05 | created | `crates/pagehog-core/**` | Block 1 core crate (ADR-009) |
| 2026-11-05 | created | `src-tauri/**` | Block 1 Tauri shell |
| 2026-11-05 | created | `src/**`, `tests/frontend/**` | Block 1 React shell and tests |
| 2026-11-05 | created | `tests/fixtures/**`, `tests/pdf_verification/**`, `tests/scripts/**` | Block 1 test assets |
| 2026-11-05 | created | `scripts/make_fixtures.py`, `check_monochrome.py`, `check_offline.py`, `license_audit.py`, `windows_verify.ps1` | Block 1 tooling |
| 2026-11-05 | created | `assets/third_party/pdfium/**` | PDFium license texts |
| 2026-11-05 | created | `docs/ENGINE_LIMITATIONS.md`, `UNDO_REDO.md`, `DOCUMENT_SAFETY.md`, `SESSIONS.md`, `WINDOWS.md`, `WINDOWS_TEST_CHECKLIST.md`, `LICENSE_AUDIT.md` | Block 1 documentation |
| 2026-11-05 | rewritten | `CLAUDE.md`, `ARCHITECTURE.md`, `DEPENDENCIES.md`, `LICENSES.md`, `TESTING.md`, `PROJECT_TREE.md` | Block 1 |
| 2026-11-05 | decision | planned `src/state/history/` (TypeScript) removed | undo/redo lives in Rust (ADR-010) |
| 2026-11-06 | created | `assets/themes/tokens.css` | Block 2 theme tokens |
| 2026-11-06 | created | `src/ui/**` (components, icons, theme engine, `ui.css`) | Block 2 UI kit |
| 2026-11-06 | created | `src/app/AppShell.tsx`, `Sidebar.tsx`, `views/*` | Block 2 shell |
| 2026-11-06 | created | `src/state/settings/`, `src/state/navigation/`, `src/utils/path.ts`, `src/features/workspace/useAppInfo.ts` | Block 2 state |
| 2026-11-06 | created | `crates/pagehog-core/src/settings.rs`, `src-tauri/src/commands/settings.rs` | Block 2 settings |
| 2026-11-06 | created | `tests/frontend/{uiKit,theme,settingsStore,tokensContrast,path}.test.*` | Block 2 tests |
| 2026-11-06 | created | `docs/screenshots/*.png` | reference renders |
| 2026-11-06 | rewritten | `src/app/App.tsx`, `src/app/app.css`, `src/features/workspace/StatusPanel.tsx`, `tests/frontend/App.test.tsx`, `docs/DESIGN_SYSTEM.md` | Block 2 |
| 2026-12-16 | created | `crates/pagehog-core/src/{model,modules}/**`, `engine/{ops,pdfium_backend,lopdf_annotations}.rs` | engine and modules for all initial tools |
| 2026-12-16 | rewritten | `crates/pagehog-core/src/session/model.rs`, `engine/mod.rs` | page-level document model, new trait methods |
| 2026-12-16 | created | `src-tauri/src/commands/{documents,tools}.rs`, `src-tauri/tauri.windows.conf.json`, `src-tauri/resources/*` | IPC and PDFium bundling |
| 2026-12-16 | created | `src/features/{viewer,organizer,annotate,merger,nup,pages}/**`, `src/hooks/**`, `src/state/{document,open}/**`, `src/services/{files,jobs}.ts`, `src/utils/{pageRanges,units}.ts` | frontend for all initial tools |
| 2026-12-16 | removed | `src/app/views/ToolPlaceholderView.tsx` | tools exist now |
| 2026-12-16 | created | `scripts/fetch_pdfium.ps1`, `scripts/fetch_pdfium_linux.py` | PDFium setup |
| 2026-12-16 | created | `crates/pagehog-core/tests/{pdf_operations,annotations_and_viewer}.rs`, `tests/frontend/{pageRanges,viewerLayout,reorder,annotationGeometry,mergeAndNup}.test.ts` | tests |
