use super::base::{self, EntityType};
use super::support::{self, DbBmc, WriteField};
use crate::model::{Chat, ChatForCreate, ChatForUpdate, Id, ModelChange, ModelManager, Result};

/// Chat queries and writes
pub struct ChatBmc;

/// Chat operations
impl ChatBmc {
	pub async fn create(mm: &ModelManager, input: ChatForCreate) -> Result<Id> {
		mm.write(move |db| {
			let mut fields: Vec<WriteField<'_>> = Vec::with_capacity(2);
			fields.push(("title", &input.title));
			if let Some(description) = &input.description {
				fields.push(("description", description));
			}
			let id = support::create::<Self>(db, &fields)?;
			Ok((id, Some(ModelChange::ChatCreated(id))))
		})
		.await
	}

	pub async fn get(mm: &ModelManager, id: Id) -> Result<Chat> {
		let chat = mm
			.db()
			.run(move |db| db.fetch_first("SELECT id, ctime, mtime, title, description FROM chat WHERE id = ?1", [id]))
			.await?;
		base::get::<Self>(id, chat)
	}

	pub async fn list(mm: &ModelManager, limit: Option<u32>) -> Result<Vec<Chat>> {
		mm.db()
			.run(move |db| {
				db.fetch_all(
					"SELECT id, ctime, mtime, title, description FROM chat ORDER BY ctime ASC, id ASC LIMIT ?1",
					[base::list_limit(limit)],
				)
			})
			.await
	}

	pub async fn update(mm: &ModelManager, id: Id, input: ChatForUpdate) -> Result<usize> {
		if input.title.is_none() && input.description.is_none() {
			return Ok(0);
		}
		mm.write(move |db| {
			let mut fields: Vec<WriteField<'_>> = Vec::with_capacity(2);
			if let Some(title) = &input.title {
				fields.push(("title", title));
			}
			if let Some(description) = &input.description {
				fields.push(("description", description));
			}
			let count = support::update::<Self>(db, id, &fields)?;
			Ok((count, (count != 0).then_some(ModelChange::ChatUpdated(id))))
		})
		.await
	}
}

/// Chat metadata for shared BMC operations
impl DbBmc for ChatBmc {
	type Entity = Chat;

	const TABLE: &'static str = "chat";
	const ENTITY_TYPE: EntityType = EntityType::Chat;
}
