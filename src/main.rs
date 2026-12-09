// region:    --- Modules

mod action;
mod app;
mod assets;
mod comp;
mod error;
mod event;
mod fmc;
mod global;
#[allow(unused)]
mod model;
mod support;
mod theme;
mod view;
mod win;

// endregion: --- Modules
use app::run_app;
pub use error::{Error, Result};

fn main() {
	run_app();
}
