# Features

Status values: IMPLEMENTED, IN PROGRESS, PLANNED. "Implemented" means verified on Linux unless stated. Nothing has been verified on Windows.

## Initial modules

| Feature | Block | Status |
|---|---|---|
| Brand identity, icons | 0 | IMPLEMENTED |
| Core services: engine abstraction, safe output, undo/redo, sessions, jobs, storage, logging | 1 | IMPLEMENTED (Linux) |
| Tauri shell with CSP and session IPC, empty window with status panel and session tabs | 1 | IMPLEMENTED (shell type-checked on Linux only, never run) |
| Glass app shell, sidebar navigation, theme engine (system, dark, light), UI kit, persisted settings, clear history | 2 | IMPLEMENTED (Linux, visually reviewed in Firefox only) |
| PDF viewer (zoom, fit, search, thumbnails, page jump) | 3 | IMPLEMENTED (engine Linux-tested, UI not run) |
| Merger: import, drag and drop, reorder, remove, clear, unlock, progress, cancel, bad-file handling | 4 | IMPLEMENTED (engine Linux-tested, UI not run) |
| N-up: 2, 4, 6, 8, 9, 16 and custom grid, orientation, paper sizes, margins, gutter, ordering, direction, custom order, preview | 5 | IMPLEMENTED (engine Linux-tested, UI not run) |
| Page Organizer: thumbnails, drag reorder, delete, rotate, duplicate, extract, insert from other PDF, multi-select, undo/redo | 6 | IMPLEMENTED (engine Linux-tested, UI not run) |
| Annotations: pen, highlighter, eraser (own annotations), line, rectangle, circle, arrow, text, select, delete, thickness, opacity, undo/redo, zoom, page navigation, save into PDF | 7 | IMPLEMENTED (engine Linux-tested, UI not run) |

Not implemented: text selection and copy, custom N-up presets in the database, annotation colours beyond black and white.

## Future modules

| Area | Items | Block |
|---|---|---|
| Editing | add text, images, signatures, watermarks, headers, footers, page numbers, crop, resize, background, existing-text editing where feasible | 8 |
| Image conversion | JPG/PNG/WebP to PDF, PDF to JPG/PNG, text to PDF | 9 |
| PDF hygiene | compression, metadata, password protect, authorized password removal | 10 |
| OCR | searchable scanned PDFs, local engine | 11 |
| Office conversion | Word, Excel, PowerPoint to PDF and PDF to Word | 12 |
| Advanced | comparison, secure redaction, forms, bookmarks, repair | 13 |
| Productivity | batch, presets, favorites, shortcuts, history, workspace | 14 |
| Distribution | Windows installer | 15 |
