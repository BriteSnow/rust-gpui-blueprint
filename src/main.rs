// region:    --- Modules

mod action;
mod app;
mod assets;
mod error;
mod global;
mod support;
mod theme;
mod view;
mod win;

pub use error::{Error, Result};

// endregion: --- Modules

use app::run_app;

fn main() {
	run_app();
}
