# Offline and Privacy Verification

## Design controls

| Control | Mechanism |
|---|---|
| No remote assets | all fonts, icons, scripts, styles bundled; CSP `default-src 'self'` |
| No network plugins | Tauri http, shell, updater plugins never added; capabilities file lists only fs dialogs and app commands |
| No network crates | `cargo-deny` ban list: `reqwest`, `hyper`, `ureq`, `isahc`, `curl`, `surf`, `attohttpc`, `tungstenite` |
| No telemetry | no analytics SDKs; `npm` audit script rejects known telemetry packages |
| Safe files | originals opened read-only for edits; output via temp file, verify, atomic rename |
| Local data | database, logs and cache only under `%APPDATA%\Pagehog` and `%LOCALAPPDATA%\Pagehog` |

## Status

| Item | Status |
|---|---|
| Static scan for remote URLs and network packages (`scripts/check_offline.py`) | Implemented, passes (scans sources, built frontend in `dist/`, the Windows normal and build crate tree, `package.json`) |
| `deny.toml` ban list | Implemented, passes |
| Fonts, icons, logos bundled locally, CSP restricts to local and IPC | Implemented. Fonts load from bundled files; the built frontend contains no remote URL other than allowed namespaces |
| Runtime firewall and adapter-off tests | Not run (need Windows) |
| Clean-machine install test | Not run (no installer yet) |

## Verification procedure (static parts scripted in Block 1, runtime parts completed in Block 15)

1. Static: `python scripts/check_offline.py` scans `src/`, `src-tauri/src/`, `crates/pagehog-core/src/`, `index.html` and `dist/` for `http`, `https`, `ws`, `wss` and `ftp` URLs outside a short allow-list (XML namespaces, the local IPC host, the dev server, framework error links), checks the Windows normal and build crate tree for banned crates, and checks `package.json` for banned packages.
2. Dependency: `cargo deny --locked check licenses bans sources` passes.
3. Runtime block: create a Windows Firewall outbound block rule for `pagehog.exe`, run all test workflows, confirm they pass.
4. Adapter off: disable Wi-Fi and Ethernet, repeat the workflows.
5. Observation: during a full session, `netstat -ano` and Resource Monitor show no connection owned by `pagehog.exe`.
6. Clean machine: install in a Windows 11 VM with networking disabled, run smoke tests.

## Honest limits

WebView2 is a Microsoft runtime and may do its own housekeeping outside the app's control. The guarantee is about Pagehog's own code and its own process behavior, enforced by the process-level firewall rule in step 3.

## Notes

`Cargo.lock` contains `reqwest` and `hyper` because Tauri uses them for its Android and iOS targets and because some crates use them as dev-dependencies. They are not in the Windows normal or build dependency tree, which is what ships (ADR-014). `deny.toml` still bans them for the Windows target so an accidental future dependency fails the check.
