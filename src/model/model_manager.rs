use super::change::ChangeBus;
use super::store::{BlockingDb, Db, SCHEMA};
use super::{ModelChange, ModelChangeReceiver, Result};
use std::sync::Arc;
use tokio::runtime::Handle;

#[derive(Clone)]
pub struct ModelManager {
	db: Arc<Db>,
	changes: Arc<ChangeBus>,
}

/// Constructor
impl ModelManager {
	pub async fn new(runtime: Handle) -> Result<Self> {
		let db = Db::new_in_memory(runtime).await?;
		let db = init_db(db).await?;
		Ok(Self {
			db: Arc::new(db),
			changes: Arc::new(ChangeBus::new()),
		})
	}
}

/// Accessors
impl ModelManager {
	pub(in crate::model) fn db(&self) -> &Db {
		&self.db
	}
}

/// Change events
impl ModelManager {
	/// Creates an independent subscription to future publications, with no replay.
	/// Drain it while in use and drop it when done; pending events are not bounded.
	pub fn subscribe_changes(&self) -> ModelChangeReceiver {
		self.changes.subscribe()
	}

	/// Publishes a committed write's change before the blocking task returns.
	pub(in crate::model) async fn write<T: Send + 'static>(
		&self,
		write: impl FnOnce(&BlockingDb) -> Result<(T, Option<ModelChange>)> + Send + 'static,
	) -> Result<T> {
		let changes = self.changes.clone();
		self.db
			.run(move |db| {
				let (value, change) = write(db)?;
				if let Some(change) = change {
					changes.publish(change);
				}
				Ok(value)
			})
			.await
	}
}

// region:    --- Support

async fn init_db(db: Db) -> Result<Db> {
	db.run(|db| db.init_schema(SCHEMA)).await?;
	Ok(db)
}

// endregion: --- Support
