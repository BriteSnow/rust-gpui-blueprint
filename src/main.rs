// region:    --- Modules

mod app;
mod error;
mod support;
mod view;

pub use error::{Error, Result};

// endregion: --- Modules

use app::run_app;

fn main() {
	run_app();
}
