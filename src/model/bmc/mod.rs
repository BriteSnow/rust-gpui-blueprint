//! Database model components for chat and message operations.

// region:    --- Modules

mod base;
mod chat_bmc;
mod message_bmc;
mod support;

pub use chat_bmc::ChatBmc;
pub use message_bmc::MessageBmc;

// endregion: --- Modules
