# Rust GPUI Blueprint

A blueprint for building Rust desktop apps with GPUI. Its mini apps demonstrate reusable patterns for UI, state, and storage.

## GPUI version

Uses the official [GPUI 0.3.0](https://crates.io/crates/gpui) crate.

See the [official GPUI documentation](https://gpui.rs).

Before building on Linux, follow the [GPUI setup instructions for Linux](https://gpui.rs/docs/platforms/linux/).

## What's included

- A mini app architecture backed by SQLite.

- Hello and Chat demos. Chat displays stored conversations and messages.

- App-wide preferences and light and dark themes.

- Global keyboard shortcuts for zooming.

## SQLite and the BMC/FMC pattern

- **Backend Model Controllers (BMCs):** Plain Rust APIs with no GPUI dependency. The SQLite store runs blocking database work on Tokio.

- **Frontend Model Controllers (FMCs):** GPUI entities that expose model operations to the UI and forward committed changes as typed events.

- **State and views:** State subscribes to events, caches displayed data, and notifies GPUI when a pane needs to redraw. Views render from state without querying the database.

- **Scheduling:** Tokio handles blocking database work, while the GPUI scheduler handles UI updates and rendering.

## Work in progress

The project is under active development by [Jeremy Chone](https://youtube.com/jeremychone) from [BriteSnow](https://britesnow.com).

## Coming soon

- Sending messages in Chat. The current demo is read-only and uses an in-memory SQLite database.

- Support for multiple LLM providers and models.

- Patterns for interactive charts.

- Patterns for building application settings.

## Run the demo

Run the demo from the repository root with `cargo run`.
