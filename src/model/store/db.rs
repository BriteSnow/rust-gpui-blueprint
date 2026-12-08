use crate::model::Result;
use modql::SqliteFromRow;
use rusqlite::types::FromSql;
use rusqlite::{Connection, OptionalExtension, Params, TransactionBehavior};
use std::sync::{Arc, Mutex};
use tokio::runtime::Handle;

pub(in crate::model) struct Db {
	runtime: Handle,
	blocking: Arc<BlockingDb>,
}

pub(in crate::model) struct BlockingDb {
	conn: Mutex<Connection>,
}

/// Blocking task dispatch
impl Db {
	pub(in crate::model) async fn new_in_memory(runtime: Handle) -> Result<Self> {
		let blocking = runtime.spawn_blocking(BlockingDb::new_in_memory).await??;
		Ok(Self {
			runtime,
			blocking: Arc::new(blocking),
		})
	}

	pub(in crate::model) async fn run<T: Send + 'static>(
		&self,
		work: impl FnOnce(&BlockingDb) -> Result<T> + Send + 'static,
	) -> Result<T> {
		let blocking = self.blocking.clone();
		self.runtime.spawn_blocking(move || work(&blocking)).await?
	}
}

/// Connection and schema initialization
impl BlockingDb {
	fn new_in_memory() -> Result<Self> {
		let conn = Connection::open_in_memory()?;
		conn.pragma_update(None, "foreign_keys", true)?;
		Ok(Self {
			conn: Mutex::new(conn),
		})
	}

	pub(in crate::model) fn init_schema(&self, schema: &'static str) -> Result<()> {
		let mut conn = self.conn.lock()?;
		let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
		tx.execute_batch(schema)?;
		tx.commit()?;
		Ok(())
	}
}

// region:    --- Support

/// Blocking SQLite query helpers
impl BlockingDb {
	pub(in crate::model) fn exec(&self, sql: impl AsRef<str>, params: impl Params) -> Result<usize> {
		let conn = self.conn.lock()?;
		Ok(conn.execute(sql.as_ref(), params)?)
	}

	pub(in crate::model) fn exec_returning<T>(&self, sql: impl AsRef<str>, params: impl Params) -> Result<Option<T>>
	where
		T: FromSql,
	{
		let mut conn = self.conn.lock()?;
		let tx = conn.transaction()?;
		let value = tx.query_row(sql.as_ref(), params, |row| row.get(0)).optional()?;
		tx.commit()?;
		Ok(value)
	}

	pub(in crate::model) fn fetch_first<T>(&self, sql: impl AsRef<str>, params: impl Params) -> Result<Option<T>>
	where
		T: SqliteFromRow,
	{
		let conn = self.conn.lock()?;
		Ok(conn
			.query_row(sql.as_ref(), params, T::sqlite_from_row)
			.optional()?)
	}

	pub(in crate::model) fn fetch_all<T>(&self, sql: impl AsRef<str>, params: impl Params) -> Result<Vec<T>>
	where
		T: SqliteFromRow,
	{
		let conn = self.conn.lock()?;
		let mut stmt = conn.prepare_cached(sql.as_ref())?;
		let rows = stmt.query_map(params, T::sqlite_from_row)?;
		Ok(rows.collect::<rusqlite::Result<Vec<T>>>()?)
	}
}

// endregion: --- Support
