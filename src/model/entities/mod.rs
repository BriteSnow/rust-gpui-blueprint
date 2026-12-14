//! Domain entities and create/update data types used by the model layer.

// region:    --- Modules

mod chat;
mod message;

pub use chat::{Chat, ChatForCreate, ChatForUpdate};
pub use message::{Author, Message, MessageForCreate, MessageForUpdate};

// endregion: --- Modules
