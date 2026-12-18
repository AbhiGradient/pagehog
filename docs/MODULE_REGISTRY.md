# Module Registry

Status verified on Linux only. No module has been run on Windows.

| Module | Path | Block | Status | Responsibility |
|---|---|---|---|---|
| error | `crates/pagehog-core/src/error.rs` | 1 | IMPLEMENTED | `AppError`, stable codes, DTO |
| paths | `crates/pagehog-core/src/paths.rs` | 1 | IMPLEMENTED | data, log, temp, cache folders |
| logging | `crates/pagehog-core/src/logging.rs` | 1 | IMPLEMENTED | rotating local log file |
| storage | `crates/pagehog-core/src/storage/` | 1 | IMPLEMENTED | SQLite, migrations, settings, recents, operations |
| engine | `crates/pagehog-core/src/engine/` | 1 | IMPLEMENTED | backend trait, capabilities, registry, lopdf backend |
| safe_output | `crates/pagehog-core/src/safe_output.rs` | 1 | IMPLEMENTED | verified atomic output |
| history | `crates/pagehog-core/src/history/` | 1 | IMPLEMENTED | undo and redo |
| session | `crates/pagehog-core/src/session/` | 1 | IMPLEMENTED | multi-document sessions, tab order, document model |
| jobs | `crates/pagehog-core/src/jobs/` | 1 | IMPLEMENTED | background execution |
| shell commands | `src-tauri/src/commands/` | 1 | IMPLEMENTED (type-checked only) | IPC handlers |
| ipc client | `src/services/ipc/` | 1 | IMPLEMENTED | typed IPC wrappers |
| workspace state | `src/state/workspace/` | 1 | IMPLEMENTED | session mirror store |
| workspace UI | `src/features/workspace/` | 1 | IMPLEMENTED | tabs and status panel |
| branding | `assets/` | 0 | IMPLEMENTED | logos, icons, fonts, third-party notices |
| settings | `crates/pagehog-core/src/settings.rs` | 2 | IMPLEMENTED | validated allow-list of user preferences |
| settings commands | `src-tauri/src/commands/settings.rs` | 2 | IMPLEMENTED (type-checked only) | get, set, recent list, clear history |
| ui kit | `src/ui/` | 2 | IMPLEMENTED | buttons, dialog, dropdown, tooltip, progress, skeleton, empty state, badges, icons |
| theme engine | `src/ui/theme/`, `assets/themes/` | 2 | IMPLEMENTED | tokens, system, dark, light |
| app shell and views | `src/app/` | 2 | IMPLEMENTED | sidebar, top bar, Home, Settings |
| settings and navigation state | `src/state/settings/`, `src/state/navigation/` | 2 | IMPLEMENTED | stores |
| model | `crates/pagehog-core/src/model/` | 3 | IMPLEMENTED | annotation types, page geometry |
| pdfium backend | `crates/pagehog-core/src/engine/pdfium_backend.rs` | 3 | IMPLEMENTED | render, search, assemble, compose |
| annotation writer | `crates/pagehog-core/src/engine/lopdf_annotations.rs` | 7 | IMPLEMENTED | real annotations with appearance streams |
| document module | `crates/pagehog-core/src/modules/document/`, `src/features/{viewer,organizer,annotate,pages}/` | 3, 6, 7 | IMPLEMENTED | model edits, save, render, search and their screens |
| merger | `crates/pagehog-core/src/modules/merger/`, `src/features/merger/` | 4 | IMPLEMENTED | merge |
| nup | `crates/pagehog-core/src/modules/nup/`, `src/features/nup/` | 5 | IMPLEMENTED | N-up |
| document and open state | `src/state/document/`, `src/state/open/` | 3 | IMPLEMENTED | per-session document mirror, opening files |
