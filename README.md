# Rust GPUI Cookbook

This cookbook demonstrates production patterns for building full desktop applications in Rust with GPUI and GPUI Component.

## What the cookbook covers

- Mini apps that demonstrate different recipes, starting with Hello and Chat.

- Light and dark themes, plus keyboard shortcuts for zoom.

- Scalable GPUI patterns for managing and displaying data without blocking the UI.

- A data model organized around Backend Model Controllers (BMCs) and Frontend Model Controllers (FMCs), with events that keep the UI in sync with model changes.

- SQLite integration and best practices for desktop applications.

## Work in progress

The cookbook is under active development by [Jeremy Chone](https://youtube.com/jeremychone) from [BriteSnow](https://britesnow.com).

## Coming soon

- Sending messages in the Chat mini app. Today, it only displays messages from an in-memory SQLite database.

- Connectivity across LLM providers and models.

- Patterns for interactive charts.

- Patterns for building application settings.

## Run the demo

Run the demo from the repository root with `cargo run`.
