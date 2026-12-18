# Windows 11 Target: Requirements and Test Status

## Honest status

**Nothing in this project has been built or run on Windows.** Development so far happened on Linux. The Windows dependency graph was resolved and audited (`cargo tree`, `cargo deny`, `cargo metadata` with `--target x86_64-pc-windows-msvc`), which proves that the crates exist and their licenses, not that the code compiles or behaves correctly on Windows.

Do not describe the app as Windows-compatible until the checklist in `docs/WINDOWS_TEST_CHECKLIST.md` has been run on a real Windows 11 machine and its results recorded in `docs/PROJECT_STATUS.md`.

| Area | Status |
|---|---|
| Core crate logic (history, sessions, jobs, storage, engine, safe output) | Tested on Linux only |
| Tauri shell compile | Type-checked on Linux only (see `PROJECT_STATUS.md`), never compiled for Windows |
| WebView2 behavior, CSP, fonts, backdrop blur | Not tested |
| File locking, atomic rename, long paths, drag and drop | Not tested |
| Installer | Not built |

## Build requirements on Windows (from vendor documentation, verify on first build)

| Need | Detail |
|---|---|
| OS | Windows 11, 64-bit (target `x86_64-pc-windows-msvc`) |
| C++ toolchain | Visual Studio 2022 Build Tools, workload "Desktop development with C++", with a Windows 11 SDK |
| Rust | stable, MSVC toolchain, `rust-version` 1.90 or newer (workspace setting) |
| Node.js | current LTS (Vite 8 and Vitest 5 need a recent Node) |
| WebView2 | Evergreen runtime; included with Windows 11 |
| Installer tooling | Tauri's bundler uses NSIS. It normally downloads NSIS and helper tools on first use, so the build machine needs internet once, or the tools must be pre-installed |
| Python 3 | only for the helper scripts (`scripts/*.py`) |

## Windows-specific design points to verify

| Topic | Risk | Plan |
|---|---|---|
| Atomic output | rename over existing file, rename onto an existing file | `tempfile` persist and persist_noclobber; test in checklist |
| File locking | an open viewer or antivirus can hold a file | Rust opens files with shared read/write/delete by default; viewer must not hold exclusive handles; retry with backoff on sharing violations (Block 4) |
| Same-file detection | different spellings, 8.3 names, case | `same-file` uses file identity; test on NTFS |
| Long paths | paths over 260 chars | test; enable long-path manifest or use extended-length prefix if needed |
| Reserved names | `CON`, `NUL`, trailing dot or space | validate output file names (Block 4) |
| Synced folders | OneDrive and similar may lock or virtualize files | test saving into a synced folder |
| Data location | database in `%APPDATA%` (Roaming) | acceptable for now; revisit if profile roaming matters |
| DPI scaling | 100, 125, 150, 200 percent | WebView2 handles DPI; manual review in Block 2 |
| Console window | release build must not open one | `windows_subsystem = "windows"` is set in `src-tauri/src/main.rs`; verify |
| PDFium DLL | must be located next to the executable and loaded by explicit path | Block 3; DLL imports only system DLLs by string scan (no VC runtime), confirm with `dumpbin /dependents` on Windows |
| Drag and drop | file paths from Explorer | Block 4, test with long names and Unicode |
| Firewall test | block outbound for `pagehog.exe` | `docs/OFFLINE_VERIFICATION.md` |

## Packaging considerations (decide in Block 15)

| Choice | Notes |
|---|---|
| NSIS versus MSI | NSIS is configured now; MSI (WiX) is an alternative |
| WebView2 install mode | currently `skip` (Windows 11 ships it). `offlineInstaller` embeds the runtime (large) and is the fully offline option for machines that lack it |
| Per-user versus per-machine | per-user avoids admin prompts |
| Code signing | unsigned installers trigger SmartScreen warnings; signing needs a certificate |
| Third-party notices | PDFium and dependency license texts must ship with the installer (`assets/third_party/pdfium/`) |
| Uninstaller | must offer to keep or remove `%APPDATA%\Pagehog` and `%LOCALAPPDATA%\Pagehog` |

## How to run the verification on Windows

```text
powershell -ExecutionPolicy Bypass -File scripts/windows_verify.ps1
```

The script is unexecuted draft code written on Linux. Treat its first run as a test of the script itself.
