//! Single-line text input component, including its editing state, rendering, and key bindings.

// region:    --- Modules

mod input_impl;
mod input_keys;
mod input_state;
mod input_text;

pub use input_impl::Input;
pub use input_keys::bind_input_keys;
pub use input_state::{InputEvent, InputState};

// endregion: --- Modules
