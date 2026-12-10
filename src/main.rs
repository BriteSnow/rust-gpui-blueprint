// region:    --- Modules

mod error;
mod event;
mod gui;
#[allow(unused)]
mod model;
mod support;

// Reexport the GUI modules so their existing `crate::<module>` paths keep resolving.
pub use error::{Error, Result};
// endregion: --- Modules
use gui::run_app;
pub use gui::{action, app, assets, comp, fmc, global, theme, view, win};

fn main() {
	run_app();
}
