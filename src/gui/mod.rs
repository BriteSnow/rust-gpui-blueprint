//! GUI application modules for actions, components, views, themes, and assets.

// region:    --- Modules
mod support;

pub mod action;
pub mod app;
pub mod assets;
pub mod comp;
pub mod fmc;
pub mod global;
pub mod theme;
pub mod view;
pub mod win;

pub use app::run_app;

// endregion: --- Modules
