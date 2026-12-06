// region:    --- Modules

mod action;
mod app;
mod error;
mod global;
mod support;
mod view;
mod win;

pub use error::{Error, Result};

// endregion: --- Modules

use app::run_app;

fn main() {
	run_app();
}
