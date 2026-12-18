# Architecture

## Overview

```text
+--------------------------- Tauri window (WebView2) ---------------------------+
|  src/ (React + TypeScript)                                                    |
|    app -> features/workspace -> state/workspace -> services/ipc  (typed IPC)  |
+--------------------------------------|----------------------------------------+
                                       | commands (JSON) + "job:event" events
+--------------------------------------v----------------------------------------+
|  src-tauri/ (Rust shell, crate pagehog-app)                                   |
|    commands/{app,sessions,jobs}  ->  AppState (paths, db, engines, sessions,   |
|                                       jobs)                                    |
+--------------------------------------|----------------------------------------+
                                       v
+---------------- crates/pagehog-core (no Tauri dependency) ----------------------+
|  engine/      PdfBackend trait, Capabilities, EngineRegistry (+fallback),      |
|               LopdfBackend  (PDFium backend arrives in Block 3)                 |
|  safe_output  temp file -> verify with every engine -> atomic rename            |
|  history/     Edit<M>, CompositeEdit, History<M>  (the only undo/redo system)    |
|  session/     SessionManager<M>, DocumentModel   (multi-document, per-tab state) |
|  jobs/        JobManager, cancel tokens, progress events                        |
|  settings     validated user preferences (allow-list)                            |
|  storage/     SQLite + migrations                                                |
|  paths, logging, error                                                           |
+---------------------------------------------------------------------------------+
        local disk only: user PDFs, %APPDATA%\Pagehog, %LOCALAPPDATA%\Pagehog
```

## Why a workspace with a core crate (ADR-009)

All logic that does not need a window lives in `pagehog-core`, so it compiles and is tested without a GUI toolkit. The Tauri crate only wires it to IPC. This is what allowed 59 core tests to run in the Linux development environment.

## Layers and ownership

| Layer | Directory | Owns | May depend on |
|---|---|---|---|
| Core infrastructure | `crates/pagehog-core/src/{error,paths,logging}.rs` | errors, data folders, logging | nothing in the app |
| Storage | `crates/pagehog-core/src/storage/`, `migrations/` | SQLite, schema migrations | error |
| Settings | `crates/pagehog-core/src/settings.rs` | allowed keys and values, defaults, validation | storage, error |
| Engine | `crates/pagehog-core/src/engine/` | backend trait, capabilities, registry, lopdf backend | error |
| Safe output | `crates/pagehog-core/src/safe_output.rs` | atomic verified writes | engine, error |
| History | `crates/pagehog-core/src/history/` | undo and redo | error |
| Session | `crates/pagehog-core/src/session/` | open documents, tab order, per-session model and history | engine (info types), history, error |
| Jobs | `crates/pagehog-core/src/jobs/` | background execution and cancel | error |
| Modules (planned) | `crates/pagehog-core/src/modules/<tool>/` | tool logic | all of the above |
| Commands | `src-tauri/src/commands/` | thin IPC handlers | core crate |
| Shell state | `src-tauri/src/state.rs` | construction of services | core crate |
| IPC client | `src/services/ipc/` | typed command wrappers | none |
| State | `src/state/` | mirrors of backend state | services |
| UI kit | `src/ui/` | design system components, icons, theme engine | state (theme reads the settings store) |
| App shell | `src/app/` | sidebar, top bar, views, navigation | features, state, ui |
| Features | `src/features/<area>/` | screens and hooks | state, services, ui |
| Navigation and settings state | `src/state/navigation/`, `src/state/settings/` | current view, mirrored settings | services |
| Assets | `assets/` | icons, logos, fonts, third-party notices | none |

## Engine abstraction

```text
trait PdfBackend { id(), capabilities() -> Capabilities, inspect(path, options) -> DocumentInfo }
Capabilities: Operation -> Support { None, Partial, Full }
EngineRegistry: ordered backends
   candidates(op)           Full backends first, then Partial, others never called
   run_with_fallback(op,f)  parse/unsupported failure -> next backend
                            password, I/O, cancel, invalid input -> returned at once
   inspect_everywhere()     every inspect-capable backend (used by output verification)
```

New operations (merge, render, extract text, N-up, annotations) are added by extending the trait family with one capability at a time, each with its own fallback and tests. Backends and operations are described in `docs/ENGINE_LIMITATIONS.md`, including measured weaknesses of lopdf.

## Safe output

```text
begin(sources, destination, policy)   refuse source overwrite, existing file, missing folder
write into .pagehog-*.tmp (same folder)
commit(verify)  flush + sync -> verify (all engines agree) -> atomic rename (no-clobber by default)
failure at any point -> temp deleted, destination untouched
```

Details: `docs/DOCUMENT_SAFETY.md`.

## History and sessions

One `History<M>` per open document, owned by its `Session<M>`. `SessionManager<M>` keeps tab order, the active tab and independent state per document. Edits are `Edit<M>` objects that mutate the in-memory `DocumentModel` only. Files change only through Save and `SafeOutput`. Details: `docs/UNDO_REDO.md`, `docs/SESSIONS.md`.

## Background jobs

`JobManager` owns a small tokio runtime. `submit(kind, work)` returns a `JobId`, `work` runs on a blocking worker with a `JobContext` for progress and cancellation. Events (`started`, `progress`, `finished`, `failed`, `cancelled`) go to an `EventSink`; the shell forwards them as the Tauri event `job:event`. A semaphore bounds concurrency (2 in the shell). A panic inside a job becomes a `failed` event.

## Viewer and large documents (Block 3, planned)

Render per visible page plus a small look-ahead. Thumbnail cache on disk, page cache in memory with a byte budget shared across sessions, keyed by `SessionId`. Rendering off the UI thread, stale requests cancelled on scroll.

## Annotations versus original content (Block 7, planned)

Pagehog annotations are exported as real PDF annotation objects with a `/NM` name prefixed `pagehog:`, with generated appearance streams. The eraser and selection only touch objects with that prefix. A flatten option burns them into the page. Original page content is never edited by the annotation module.

## Data flow example: opening a document

```text
UI -> ipc.openSession(path) -> command open_session (async)
   -> spawn_blocking: EngineRegistry.inspect (fallback aware)
   -> DocumentModel::from_info, record recent document (SQLite)
   -> SessionManager.open -> returns SessionSummary
UI store refreshes the list from list_sessions -> SessionTabs
```

## Error handling

One `AppError` enum with stable `code()` strings. Serialized to `{ code, message }` for the UI. Failures never leave partial output.

## Extension points

New tool: module + command + feature (`CLAUDE.md` section 11). New engine: implement `PdfBackend`. New edit: implement `Edit<DocumentModel>`. New UI component: add to `src/ui/` using tokens only.

## Frontend structure (Block 2)

```text
App -> AppShell -> Sidebar | top bar (SessionTabs, theme button) | View
                   View = HomeView | SettingsView | ToolPlaceholderView(route)
state:  navigationStore (route), settingsStore (values from the backend), workspaceStore (sessions)
ui:     components use tokens from assets/themes/tokens.css only
```

The route is a client-side store, not a URL router, because the app is a single window with no addressable pages. Tools are added by giving a route a real view in place of `ToolPlaceholderView`.
