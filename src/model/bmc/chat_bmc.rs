use super::base::{self, Bmc, EntityType};
use crate::model::{Chat, ChatForCreate, ChatForUpdate, Id, ModelManager, Result};

pub struct ChatBmc;

/// Chat operations
impl ChatBmc {
	pub fn create(mm: &ModelManager, input: ChatForCreate) -> Result<Id> {
		base::create::<Self>(input, |input, id, now| mm.store().insert_chat(input, id, now))
	}

	pub fn get(mm: &ModelManager, id: Id) -> Result<Chat> {
		base::get::<Self>(id, |id| mm.store().fetch_chat(id))
	}

	pub fn list(mm: &ModelManager, limit: Option<u32>) -> Result<Vec<Chat>> {
		mm.store().list_chats(base::list_limit(limit))
	}

	pub fn update(mm: &ModelManager, id: Id, input: ChatForUpdate) -> Result<usize> {
		base::update::<Self>(id, input, |id, input, mtime| {
			mm.store().update_chat(id, input, mtime)
		})
	}
}

/// Chat metadata for shared BMC operations
impl Bmc for ChatBmc {
	type Entity = Chat;
	type ForCreate = ChatForCreate;
	type ForUpdate = ChatForUpdate;

	const ENTITY_TYPE: EntityType = EntityType::Chat;
}
