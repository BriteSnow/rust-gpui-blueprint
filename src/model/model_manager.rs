use super::Result;
use super::store::{Db, SCHEMA};

pub struct ModelManager {
	db: Db,
}

/// Constructor
impl ModelManager {
	pub fn new() -> Result<Self> {
		let db = Db::new_in_memory()?;
		let db = init_db(db)?;
		Ok(Self { db })
	}
}

/// Accessors
impl ModelManager {
	pub(in crate::model) fn store(&self) -> &Db {
		&self.db
	}
}

// region:    --- Support

fn init_db(db: Db) -> Result<Db> {
	db.init_schema(SCHEMA)?;
	Ok(db)
}

// endregion: --- Support
