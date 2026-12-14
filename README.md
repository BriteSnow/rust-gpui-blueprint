# Rust GPUI Blueprint

A practical blueprint for Rust desktop apps built with [GPUI 0.3](https://crates.io/crates/gpui) and [gpui-component](https://crates.io/crates/gpui-component).

It focuses on scalable structure, reusable UI patterns, custom components, and theming.

**Tip:** Give this repo to your AI agent and ask it to extract the patterns you need.

## The gist

```
Bmc (plain Rust + SQLite on Tokio) → Fmc (GPUI, typed events) → State (display cache) → View (render)
```

- **GPUI** runs the app and rendering; **gpui-component** provides the building blocks, styled with the app's own palette.
- **BMCs** (Backend Model Controllers) are plain Rust and own model operations and SQLite access. Blocking DB work runs on Tokio.
- **FMCs** (Frontend Model Controllers) bridge models and UI with typed change events.
- **States** cache what's displayed; **Views** render it and never query the database.
- Events go up, calls go down; sibling views never talk directly.
- **Demos:** Hello, and a read-only Chat (in-memory SQLite for now).

## Code map

```
src/
├── main.rs              entry point, module wiring
├── gui/                 everything GPUI
│   ├── app/             startup and runtime (Tokio + GPUI)
│   ├── action/          color-mode and zoom actions
│   ├── assets/          app assets, icon registry
│   ├── comp/            reusable components
│   ├── fmc/             chat/message controllers, FmcRegistry
│   ├── global/          UI preferences (zoom, color mode)
│   ├── theme/           color scales, schemes, component styling
│   ├── view/            root and title views, screens/
│   └── win/             window positioning
└── model/               data and persistence (no GPUI)
    ├── bmc/             chat/message DB operations
    ├── entities/        chat/message types (create/update data)
    ├── store/           SQLite connection, schema, dev seed
    ├── change.rs        change events (broadcast bus)
    └── model_manager.rs model access and coordination
```

Built following the [rust10x](https://rust10x.com) best practices.

## Run

```sh
cargo run
```

On Linux, see the [GPUI platform setup](https://gpui.rs/docs/platforms/linux/). For the APIs, see the [GPUI docs](https://gpui.rs).