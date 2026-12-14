//! Theme color schemes, scales, and semantic color groups used by GUI components.

// region:    --- Modules

mod color_scheme;
mod scale;
mod scale_colors;
mod semantic_base;
mod semantic_chat;
mod semantic_side_bar;
mod theme_colors;

pub use color_scheme::ColorScheme;
pub use scale::Scale;
pub use semantic_base::BaseColors;
pub use semantic_chat::ChatColors;
pub use semantic_side_bar::SideBarColors;
pub use theme_colors::{ColorsExt, ThemeColors};

// endregion: --- Modules
