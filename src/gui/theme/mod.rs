//! GUI theme modes, colors, and component-specific theme configuration.

// region:    --- Modules

mod colors;
mod component_theme;
mod theme_mode;

pub use colors::{ColorScheme, ColorsExt, ThemeColors};
pub(crate) use component_theme::apply_component_rem_size;
pub use theme_mode::ThemeMode;

// endregion: --- Modules
