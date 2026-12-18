# Dependency Map

Arrows mean "depends on". No cycles. Tools never depend on each other and never call lopdf or PDFium directly.

```mermaid
graph TD
  subgraph Frontend
    app --> features
    app --> state
    app --> uikit["ui (kit, theme)"]
    features --> state
    features --> uikit
    uikit --> state
    state --> services
  end
  subgraph Shell["src-tauri (pagehog-app)"]
    commands --> appstate["state.rs"]
    appstate --> core
    commands --> core
  end
  subgraph core["crates/pagehog-core"]
    settings --> storage
    settings --> error
    modules --> engine
    modules --> model
    engine --> model
    modules --> safe_output
    modules --> session
    modules --> jobs
    modules --> storage
    safe_output --> engine
    session --> history
    session --> engine
    engine --> error
    history --> error
    jobs --> error
    storage --> error
    paths --> error
    logging --> error
  end
  services -. typed IPC .-> commands
```

`engine` and `model` are neutral shared layers; `model` depends on nothing but `error`. Reusable: `model`, `engine`, `safe_output`, `history`, `session`, `jobs`, `storage`, `settings`, `ui`. The theme hook in `ui` reads the settings store, which is the only place `ui` depends on `state`; components themselves depend on nothing. Database access only through `storage`.
