//! Application data-model APIs for chats, messages, persistence, and change notifications.

// region:    --- Modules

mod bmc;
mod change;
mod common;
mod entities;
mod error;
mod model_manager;
mod store;

pub use bmc::{ChatBmc, MessageBmc};
pub use change::{ModelChange, ModelChangeReceiver};
pub use common::{EpochUs, Id};
pub use entities::{Author, Chat, ChatForCreate, ChatForUpdate, Message, MessageForCreate, MessageForUpdate};
pub use error::{Error, Result};
pub use model_manager::ModelManager;
pub use store::dev_seed_db;

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

// endregion: --- Modules
