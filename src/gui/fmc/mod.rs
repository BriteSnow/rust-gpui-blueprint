//! Feature model controllers and registry for chat and message GUI events.

// region:    --- Modules

mod chat_fmc;
mod message_fmc;
mod registry;

pub use chat_fmc::{ChatEvent, ChatFmc};
pub use message_fmc::{MessageEvent, MessageFmc};
pub use registry::FmcRegistry;

// endregion: --- Modules
