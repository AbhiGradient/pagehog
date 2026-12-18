# Development Guide

## Prerequisites

| Tool | Version used | Notes |
|---|---|---|
| Rust | stable, 1.90 or newer | MSVC toolchain on Windows |
| Node.js | current LTS | |
| Python 3 | any recent | helper scripts, fixtures, render checks |
| Windows only | Visual Studio Build Tools (C++), WebView2 runtime | `docs/WINDOWS.md` |
| Linux only (type-check of the shell) | `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libxdo-dev`, `libssl-dev`, `librsvg2-dev` | |

## First setup

```text
npm install
pip install pikepdf reportlab pypdfium2 numpy cairosvg pillow fonttools
python scripts/make_fixtures.py
cargo install cargo-deny
```

## Daily commands

```text
npm run tauri dev          start the desktop app (Windows)
npm run dev                frontend only, backend calls show "Backend unavailable"
cargo test --workspace --locked
npm test
```

All checks are listed in `TESTING.md`.

## Working rules

1. Read `PROJECT_TREE.md` before creating, moving or editing files.
2. PDF operations go through the engine abstraction. Writes go through `SafeOutput`. Edits go through `Edit<M>`.
3. Add tests with the code and verify PDF output by rendering or reopening it with an independent engine.
4. Colors: black and white only (`python scripts/check_monochrome.py`).
5. No network-capable dependency (`python scripts/check_offline.py`, `cargo deny`).
6. After every block update `PROJECT_TREE.md`, `docs/PROJECT_STATUS.md`, `CHANGELOG.md`, `docs/FILE_CHANGELOG.md`, `docs/MODULE_REGISTRY.md`, `docs/DEPENDENCY_MAP.md`, `CLAUDE.md` if rules changed, and run `python scripts/license_audit.py` if dependencies changed.
7. Never claim Windows compatibility before the checklist has been run on Windows.

## Commit style

Small commits, message format `block-N: summary`.
