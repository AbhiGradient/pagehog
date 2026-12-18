# Multi-Document Workspace and Sessions

The workspace is designed for several open documents, tabs and independent editing sessions from the start. The UI for tabs arrives in later blocks, the model is in place now.

## Model

```text
SessionManager<M>
  order:   [id, id, id]          tab order
  active:  id | none
  sessions: id -> Session<M> { id, path, info: DocumentInfo, model: M, history: History<M> }
```

| Property | Behavior |
|---|---|
| Independence | Every session has its own model and its own undo history. An edit or undo in one session never affects another |
| Same file twice | Allowed, as two independent sessions. Saves never overwrite a source, so they cannot corrupt each other |
| Tab order | `move_session` reorders, `list` returns tab order |
| Active tab | Closing the active session activates its right neighbour, otherwise the last one |
| Closing | A dirty session refuses to close unless `force` is set, so the UI can ask the user first |
| Identity | `SessionId` is a random UUID shown to the UI as a string |

## IPC (Block 1)

`open_session`, `close_session`, `activate_session`, `move_session`, `list_sessions`, `undo_session`, `redo_session`. All take and return plain data. The frontend mirrors the list in `src/state/workspace/workspaceStore.ts` and renders it with `SessionTabs`.

## Resources per session (future)

Heavy resources belong to a session and are released when it closes: the PDFium document handle, the page cache budget share, the thumbnail cache entries. Block 3 must key caches by `SessionId`, and apply a global memory budget across sessions.

## Jobs and sessions

Background jobs (`JobManager`) carry their own ids and are not tied to a session. A job that works on a session must capture the data it needs up front, so closing the tab does not change a running operation. Cancel is available per job.

## Verified by

`cargo test -p pagehog-core session::` and `tests/frontend/workspaceStore.test.ts`, `SessionTabs.test.tsx`.
