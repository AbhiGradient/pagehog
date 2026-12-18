# Undo / Redo Architecture

One history system for every module. Defined before the organizer (Block 6) and annotations (Block 7) so they cannot grow incompatible ones.

## Decision

History lives in the Rust core, not in the frontend, and is generic over the document model.

```text
UI (any feature)  --edit request-->  command (IPC)  -->  SessionManager.execute(session, Edit)
UI undo / redo button  ----------->  command (IPC)  -->  SessionManager.undo / redo (session)
UI header, menus, shortcuts  <----  HistoryState { can_undo, can_redo, undo_label, redo_label, dirty }
```

The frontend only mirrors `HistoryState`. It never keeps its own stacks, so there is exactly one source of truth and Ctrl+Z means the same thing everywhere.

## Pieces (implemented in Block 1, `crates/pagehog-core/src/history/mod.rs`)

| Item | Role |
|---|---|
| `trait Edit<M>` | `label()`, `apply(&mut M)`, `revert(&mut M)`. One user-visible step. |
| `CompositeEdit<M>` | Groups several edits into one undo step. Rolls back applied children if a later child fails. |
| `History<M>` | Undo and redo stacks, bounded size, saved-point tracking, `execute`, `undo`, `redo`, `mark_clean`, `is_dirty`, `state`. |
| `SessionManager<M>` | One `History<M>` per open document, so documents never share undo state. |

## Rules for every `Edit` implementation

1. **Atomic.** `apply` and `revert` either fully succeed or leave the model unchanged.
2. **Self-contained.** An edit stores whatever it needs to revert itself (old values, removed pages). It never reads state from outside the model.
3. **No file I/O.** Edits mutate the in-memory model only. Files are written by Save, through the safe output path, never by undo or redo.
4. **Deterministic.** Applying the same edit to the same model gives the same result, so redo is exact.
5. **Pure model data.** Edits must not touch the UI. The UI re-renders from model snapshots.

## How the models plug in

| Module | Model `M` | Edits (later blocks) |
|---|---|---|
| Organizer, Block 6 | `DocumentModel` (virtual page list, in `session/model.rs`) | move, delete, rotate, duplicate, insert, extract-as-removal |
| Annotations, Block 7 | `DocumentModel` extended with an annotation store | add stroke, move, resize, restyle, delete |

Both operate on the same session model and the same history, so a single Ctrl+Z walks through page moves and annotation changes in the order the user made them.

## Dirty tracking

`History` remembers the stack position at the last save. `is_dirty` is true whenever the position differs from that saved point, so undoing back to the saved state clears the dirty flag. If the saved point is discarded (new edit after undoing past it, or dropped by the size limit), the document stays dirty until the next save. Closing a dirty session requires an explicit `force`.

## Streaming input (pen strokes, drags)

Live feedback during a drag or a freehand stroke is drawn by the UI without touching history. One `Edit` is committed when the gesture ends. Merging many tiny edits into one is therefore a UI concern and needs no history feature.

## Limits and memory

`HISTORY_LIMIT` is 200 steps per document (`src-tauri/src/state.rs`). Edits store deltas, not full copies of the document. Page bitmaps are never stored in history.

## Verified by

`cargo test -p pagehog-core history::` and `session::` (undo/redo, branch discarding, atomic failure, dirty flag, size limit, composite rollback, per-session independence).
