use crate::model::{
	Chat, ChatForCreate, ChatForUpdate, EpochUs, Id, Message, MessageForCreate, MessageForUpdate, Result,
};
use modql::SqliteFromRow;
use rusqlite::{Connection, OptionalExtension, Params, TransactionBehavior};
use std::sync::Mutex;

pub(in crate::model) struct Db {
	conn: Mutex<Connection>,
}

/// Connection and schema initialization
impl Db {
	pub(in crate::model) fn new_in_memory() -> Result<Self> {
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

/// Chat queries and writes
impl Db {
	pub(in crate::model) fn insert_chat(&self, input: ChatForCreate, id: Id, now: EpochUs) -> Result<()> {
		self.exec(
			"INSERT INTO chat (id, ctime, mtime, title, description) VALUES (?1, ?2, ?2, ?3, ?4)",
			(id, now, input.title, input.description),
		)?;
		Ok(())
	}

	pub(in crate::model) fn fetch_chat(&self, id: Id) -> Result<Option<Chat>> {
		self.fetch_first(
			"SELECT id, ctime, mtime, title, description FROM chat WHERE id = ?1",
			[id],
		)
	}

	pub(in crate::model) fn list_chats(&self, limit: u32) -> Result<Vec<Chat>> {
		self.fetch_all(
			"SELECT id, ctime, mtime, title, description FROM chat ORDER BY ctime ASC, id ASC LIMIT ?1",
			[limit],
		)
	}

	pub(in crate::model) fn update_chat(&self, id: Id, input: ChatForUpdate, mtime: EpochUs) -> Result<usize> {
		let Some(title) = input.title else {
			return Ok(0);
		};
		self.exec(
			"UPDATE chat SET title = ?1, mtime = ?2 WHERE id = ?3",
			(title, mtime, id),
		)
	}
}

/// Message queries and writes
impl Db {
	pub(in crate::model) fn insert_message(&self, input: MessageForCreate, id: Id, now: EpochUs) -> Result<()> {
		self.exec(
			"INSERT INTO message (id, chat_id, ctime, mtime, author, content)
			 VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
			(id, input.chat_id, now, input.author, input.content),
		)?;
		Ok(())
	}

	pub(in crate::model) fn fetch_message(&self, id: Id) -> Result<Option<Message>> {
		self.fetch_first(
			"SELECT id, chat_id, ctime, mtime, author, content FROM message WHERE id = ?1",
			[id],
		)
	}

	pub(in crate::model) fn update_message(&self, id: Id, input: MessageForUpdate, mtime: EpochUs) -> Result<usize> {
		let Some(content) = input.content else {
			return Ok(0);
		};
		self.exec(
			"UPDATE message SET content = ?1, mtime = ?2 WHERE id = ?3",
			(content, mtime, id),
		)
	}

	pub(in crate::model) fn list_messages_for_chat(&self, chat_id: Id, limit: u32) -> Result<Vec<Message>> {
		self.fetch_all(
			"SELECT id, chat_id, ctime, mtime, author, content
			 FROM message WHERE chat_id = ?1 ORDER BY ctime ASC, id ASC LIMIT ?2",
			(chat_id, limit),
		)
	}
}

// region:    --- Support

/// Blocking SQLite query helpers
impl Db {
	fn exec(&self, sql: impl AsRef<str>, params: impl Params) -> Result<usize> {
		let conn = self.conn.lock()?;
		Ok(conn.execute(sql.as_ref(), params)?)
	}

	fn fetch_first<T>(&self, sql: impl AsRef<str>, params: impl Params) -> Result<Option<T>>
	where
		T: SqliteFromRow,
	{
		let conn = self.conn.lock()?;
		Ok(conn
			.query_row(sql.as_ref(), params, T::sqlite_from_row)
			.optional()?)
	}

	fn fetch_all<T>(&self, sql: impl AsRef<str>, params: impl Params) -> Result<Vec<T>>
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
