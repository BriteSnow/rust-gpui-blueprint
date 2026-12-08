use super::support::DbBmc;
use crate::model::{Error, Id, Result};

// region:    --- Types

#[derive(Debug, Clone, Copy)]
pub(super) enum EntityType {
	Chat,
	Message,
}

// endregion: --- Types

pub(super) fn get<B: DbBmc>(id: Id, entity: Option<B::Entity>) -> Result<B::Entity> {
	entity.ok_or_else(|| not_found(B::ENTITY_TYPE, id))
}

pub(super) fn list_limit(limit: Option<u32>) -> u32 {
	limit.unwrap_or(100).min(1_000)
}

// region:    --- Support

fn not_found(entity_type: EntityType, id: Id) -> Error {
	format!("{entity_type:?} {id} not found").into()
}

// endregion: --- Support
