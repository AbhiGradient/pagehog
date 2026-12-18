# Testing Strategy and Current Results

## Commands

```text
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all --check
cargo deny --locked check licenses bans sources
npm test
npm run typecheck
npm run lint
npm run format:check
python scripts/make_fixtures.py
python tests/pdf_verification/render_check.py
python -m unittest discover -s tests/scripts
python scripts/check_monochrome.py
python scripts/check_offline.py
python scripts/verify_project_tree.py
python scripts/license_audit.py
```

## Results at the end of Block 2 (Linux, 2026-11-06)

| Suite | Result |
|---|---|
| Rust unit tests (`pagehog-core` lib) | 33 passed (5 new for settings) |
| Rust integration: fixtures (`engine_fixtures`) | 8 passed |
| Rust integration: engine registry fallback (`engine_registry`) | 6 passed |
| Rust integration: safe output (`safe_output`) | 13 passed (read-only-folder test skips itself when run as root, which this environment is) |
| Rust integration: verification independence | 4 passed |
| Frontend (Vitest, 9 files) | 73 passed (UI kit, theme engine, settings store, contrast of every theme token, full app flows) |
| Python quality-script tests | 11 passed |
| PDFium render verification of fixtures | 23 of 23 pass |
| `tsc`, ESLint, Prettier, rustfmt, clippy with `-D warnings` | clean |
| `cargo deny` (licenses, bans, sources, Windows target) | passes |
| Monochrome and offline static checks | pass |
| Tauri shell | `cargo check` and `cargo clippy` pass on Linux. **Not compiled or run on Windows** |

| Visual review | Production build rendered in headless Firefox 159.0 with a mocked backend, light and dark, 1280 and 1000 px, dialog, dropdown, tooltip. Screenshots in `docs/screenshots/`. **Not WebView2** |

Not run: any UI test inside the real WebView2 window, any Windows test, Windows display-scaling review, advisory database check (`cargo deny check advisories`).

## Layers

| Layer | Tool | Scope |
|---|---|---|
| Rust unit | `cargo test` | history, sessions, jobs, storage, paths, logging, page box math |
| Rust integration | `cargo test` in `crates/pagehog-core/tests/` | real PDFs through the engine, safe output, registry fallback |
| Frontend unit | Vitest, Testing Library | IPC client, stores, UI kit, theme engine, app flows, design-token contrast |
| Independent rendering | pypdfium2 (PDFium) in `tests/pdf_verification/` | fixtures open, sizes and rotations match, pages are not blank, lopdf round trips are pixel identical |
| Script tests | `unittest` in `tests/scripts/` | monochrome and offline rules |
| End to end (planned) | Playwright with `tauri-driver` | drag and drop, organizer, annotations, themes (Windows) |
| Offline | `scripts/check_offline.py`, firewall procedure | `docs/OFFLINE_VERIFICATION.md` |
| Structure | `scripts/verify_project_tree.py` | documentation matches the filesystem |

## PDF coverage matrix (requirement 6)

| Case | Fixture | Verified how |
|---|---|---|
| Unusual page dimensions | `mixed_sizes`, `unusual_boxes` (up to 14400 pt, non-zero origin, CropBox), `reversed_mediabox` | sizes asserted in Rust and compared with PDFium |
| Rotated pages | `rotated_pages`, `inherited_rotation` | rotation and swapped dimensions in Rust, PDFium render sizes |
| Mixed page sizes | `mixed_sizes` | per page sizes |
| Encrypted documents | `encrypted_*`, `owner_restricted` | password required, wrong password, correct password, PDFium agrees |
| Embedded fonts | `embedded_font` | opens and renders non-blank in PDFium |
| Large PDFs | `large_2000_pages` | page count, time budget, PDFium first and last page, round trip |
| Malformed PDFs | `zero_byte`, `not_a_pdf`, `header_only`, `truncated`, `bad_startxref` | rejected or flagged as repaired |
| Annotation rendering | `annotated` | PDFium opens and renders it. Rendering of Pagehog-created annotations is tested when they exist (Block 7) |
| Output rendering, not just file existence | round trip probe + `compare_roundtrip.py` | PDFium renders of saved files compared with originals (identical for all valid fixtures; findings in `docs/ENGINE_LIMITATIONS.md`) |

## Output verification rule

A module is not complete until its output is reopened by every engine, page count and sizes match expectations, and sampled pages match a reference render within tolerance. Verifying with the same engine that wrote the file is a known weakness until the PDFium backend lands in Block 3.

## Required scenarios for every module

Invalid and corrupted inputs, permission errors, name collisions, cancellation mid-job, very large inputs, several concurrent jobs, original file hash unchanged after every operation.

## PDF tests with PDFium (current)

Integration tests render real PDFs and compare pixels, so they need a PDFium library. Set `PAGEHOG_PDFIUM_DIR` to a folder containing it.

- Linux: `python scripts/fetch_pdfium_linux.py`, then `PAGEHOG_PDFIUM_DIR=src-tauri/resources cargo test -p pagehog-core`
- Windows: `powershell -File scripts/fetch_pdfium.ps1`, then set `PAGEHOG_PDFIUM_DIR` to `src-tauri\resources`

Results on Linux, 2026-12-16: 58 Rust unit tests, 13 plus 9 new integration tests, 99 frontend tests. Gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo deny check`, `npm run typecheck`, `lint`, `format:check`, `test`, `build`, `check_monochrome.py`, `check_offline.py`, `verify_project_tree.py`.
