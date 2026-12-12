use crate::model::{Id, Message, MessageBmc, MessageForCreate, ModelManager, Result};
use gpui::{App, AppContext, EventEmitter, Task};

pub struct MessageFmc {
	mm: ModelManager,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageEvent {
	Created { id: Id, chat_id: Id },
	Updated { id: Id, chat_id: Id },
	Resync,
}

/// Constructor
impl MessageFmc {
	pub fn new(mm: ModelManager) -> Self {
		Self { mm }
	}
}

/// Queries
impl MessageFmc {
	pub fn list_for_chat(&self, chat_id: Id, limit: Option<u32>, app: &App) -> Task<Result<Vec<Message>>> {
		let mm = self.mm.clone();
		app.background_spawn(async move { MessageBmc::list_for_chat(&mm, chat_id, limit).await })
	}
}

/// Commands
impl MessageFmc {
	/// Persists a message; the backend publishes the change after the write.
	pub fn create(&self, input: MessageForCreate, app: &App) -> Task<Result<Id>> {
		let mm = self.mm.clone();
		app.background_spawn(async move { MessageBmc::create(&mm, input).await })
	}
}

/// Conversation scope
impl MessageEvent {
	pub fn is_for_chat(&self, chat_id: Id) -> bool {
		match self {
			Self::Created { chat_id: parent, .. } | Self::Updated { chat_id: parent, .. } => *parent == chat_id,
			Self::Resync => false,
		}
	}
}

/// Committed message changes
impl EventEmitter<MessageEvent> for MessageFmc {}

// region:    --- Tests

#[cfg(test)]
mod tests {
	use super::*;
	use crate::model::{ChatBmc, dev_seed_db};
	use tokio::runtime::Handle;

	type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>; // For tests.

	#[tokio::test]
	async fn test_fmc_message_event_is_for_chat_matches_only_parent() -> Result<()> {
		// -- Setup & Fixtures
		let mm = ModelManager::new(Handle::current()).await?;
		dev_seed_db(&mm).await?;
		let chats = ChatBmc::list(&mm, Some(2)).await?;
		let [parent, other, ..] = chats.as_slice() else {
			return Err("Expected at least two seeded chats".into());
		};
		let chat_id = parent.id;
		let messages = MessageBmc::list_for_chat(&mm, chat_id, Some(1)).await?;
		let id = messages.first().ok_or("Expected a seeded message")?.id;

		// -- Exec & Check
		for event in [MessageEvent::Created { id, chat_id }, MessageEvent::Updated { id, chat_id }] {
			assert!(event.is_for_chat(chat_id), "{event:?}");
			assert!(!event.is_for_chat(other.id), "{event:?}");
		}
		assert!(!MessageEvent::Resync.is_for_chat(chat_id));
		Ok(())
	}
}

// endregion: --- Tests
