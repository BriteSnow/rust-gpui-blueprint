use super::base::{self, Bmc, EntityType};
use crate::model::{Id, Message, MessageForCreate, MessageForUpdate, ModelManager, Result};

pub struct MessageBmc;

/// Message operations
impl MessageBmc {
	pub fn create(mm: &ModelManager, input: MessageForCreate) -> Result<Id> {
		base::create::<Self>(input, |input, id, now| {
			mm.store().insert_message(input, id, now)
		})
	}

	pub fn get(mm: &ModelManager, id: Id) -> Result<Message> {
		base::get::<Self>(id, |id| mm.store().fetch_message(id))
	}

	pub fn update(mm: &ModelManager, id: Id, input: MessageForUpdate) -> Result<usize> {
		base::update::<Self>(id, input, |id, input, mtime| {
			mm.store().update_message(id, input, mtime)
		})
	}

	pub fn list_for_chat(mm: &ModelManager, chat_id: Id, limit: Option<u32>) -> Result<Vec<Message>> {
		mm.store().list_messages_for_chat(chat_id, base::list_limit(limit))
	}
}

/// Message metadata for shared BMC operations
impl Bmc for MessageBmc {
	type Entity = Message;
	type ForCreate = MessageForCreate;
	type ForUpdate = MessageForUpdate;

	const ENTITY_TYPE: EntityType = EntityType::Message;
}
