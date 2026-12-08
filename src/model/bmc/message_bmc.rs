use super::base::{self, EntityType};
use super::support::{self, DbBmc};
use crate::model::{Id, Message, MessageForCreate, MessageForUpdate, ModelChange, ModelManager, Result};

/// Message queries and writes
pub struct MessageBmc;

/// Message operations
impl MessageBmc {
	pub async fn create(mm: &ModelManager, input: MessageForCreate) -> Result<Id> {
		mm.write(move |db| {
			let chat_id = input.chat_id;
			let id = support::create::<Self>(
				db,
				&[("chat_id", &chat_id), ("author", &input.author), ("content", &input.content)],
			)?;
			Ok((id, Some(ModelChange::MessageCreated { id, chat_id })))
		})
		.await
	}

	pub async fn get(mm: &ModelManager, id: Id) -> Result<Message> {
		let message = mm
			.db()
			.run(move |db| {
				db.fetch_first(
					"SELECT id, chat_id, ctime, mtime, author, content FROM message WHERE id = ?1",
					[id],
				)
			})
			.await?;
		base::get::<Self>(id, message)
	}

	pub async fn update(mm: &ModelManager, id: Id, input: MessageForUpdate) -> Result<usize> {
		let Some(content) = input.content else {
			return Ok(0);
		};
		mm.write(move |db| {
			let chat_id = support::update_returning::<Self, Id>(db, id, &[("content", &content)], "chat_id")?;
			match chat_id {
				Some(chat_id) => Ok((1, Some(ModelChange::MessageUpdated { id, chat_id }))),
				None => Ok((0, None)),
			}
		})
		.await
	}

	pub async fn list_for_chat(mm: &ModelManager, chat_id: Id, limit: Option<u32>) -> Result<Vec<Message>> {
		mm.db()
			.run(move |db| {
				db.fetch_all(
					"SELECT id, chat_id, ctime, mtime, author, content
					 FROM message WHERE chat_id = ?1 ORDER BY ctime ASC, id ASC LIMIT ?2",
					(chat_id, base::list_limit(limit)),
				)
			})
			.await
	}
}

/// Message metadata for shared BMC operations
impl DbBmc for MessageBmc {
	type Entity = Message;

	const TABLE: &'static str = "message";
	const ENTITY_TYPE: EntityType = EntityType::Message;
}
