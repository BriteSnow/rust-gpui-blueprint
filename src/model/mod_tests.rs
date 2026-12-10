type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

use super::*;
use crate::event::new_mpsc_bounded_default;
use rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY;
use std::sync::mpsc;
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::spawn;
use tokio::sync::broadcast::error::{RecvError, TryRecvError};
use tokio::time::timeout;
use uuid::Uuid;

#[tokio::test]
async fn test_model_model_manager_clone_shares_database() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let cloned_mm = mm.clone();

	// -- Exec
	let id = create_chat(&mm, "Shared conversation").await?;
	let chat = ChatBmc::get(&cloned_mm, id).await?;

	// -- Check
	assert_eq!(chat.id, id);
	assert_eq!(chat.title, "Shared conversation");

	Ok(())
}

#[tokio::test]
async fn test_model_chat_bmc_update_preserves_creation_fields() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let id = create_chat(&mm, "Original").await?;
	let before = ChatBmc::get(&mm, id).await?;

	// -- Exec
	let count = ChatBmc::update(
		&mm,
		id,
		ChatForUpdate {
			title: Some("Renamed".into()),
			..Default::default()
		},
	)
	.await?;
	let after = ChatBmc::get(&mm, id).await?;

	// -- Check
	assert_eq!(before.id, id);
	assert_eq!(before.title, "Original");
	assert_eq!(before.ctime, before.mtime);
	assert_eq!(count, 1);
	assert_eq!(after.title, "Renamed");
	assert_eq!(after.description, None);
	assert_eq!(after.ctime, before.ctime);

	Ok(())
}

#[tokio::test]
async fn test_model_chat_bmc_update_description_and_multiple_fields() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let id = create_chat(&mm, "Original").await?;
	let before = ChatBmc::get(&mm, id).await?;
	let mut changes = mm.subscribe_changes();

	// -- Exec & Check
	for (title, description, expected_title) in [
		(None, "Description only", "Original"),
		(Some("Renamed"), "Both fields", "Renamed"),
	] {
		let count = ChatBmc::update(
			&mm,
			id,
			ChatForUpdate {
				title: title.map(str::to_owned),
				description: Some(description.into()),
			},
		)
		.await?;
		assert_eq!(count, 1);
		assert_eq!(changes.try_recv()?, ModelChange::ChatUpdated(id));

		let chat = ChatBmc::get(&mm, id).await?;
		assert_eq!(chat.id, id);
		assert_eq!(chat.ctime, before.ctime);
		assert_eq!(chat.title, expected_title);
		assert_eq!(chat.description.as_deref(), Some(description));
	}
	assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));

	Ok(())
}

#[tokio::test]
async fn test_model_message_bmc_update_preserves_chat_and_author() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let chat_id = create_chat(&mm, "Conversation").await?;
	let id = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::Ai,
			content: "Original".into(),
		},
	)
	.await?;
	let before = MessageBmc::get(&mm, id).await?;

	// -- Exec
	let count = MessageBmc::update(
		&mm,
		id,
		MessageForUpdate {
			content: Some("Edited".into()),
		},
	)
	.await?;
	let after = MessageBmc::get(&mm, id).await?;

	// -- Check
	assert_eq!(before.ctime, before.mtime);
	assert_eq!(count, 1);
	assert_eq!(after.id, id);
	assert_eq!(after.chat_id, chat_id);
	assert_eq!(after.author, Author::Ai);
	assert_eq!(after.content, "Edited");
	assert_eq!(after.ctime, before.ctime);

	Ok(())
}

#[tokio::test]
async fn test_model_message_bmc_create_rejects_missing_chat() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let chat_id = Id::from(Uuid::now_v7());

	// -- Exec
	let result = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::User,
			content: "No parent".into(),
		},
	)
	.await;

	// -- Check
	assert!(matches!(
		result,
		Err(Error::Rusqlite(rusqlite::Error::SqliteFailure(err, _))) if err.extended_code.get() == SQLITE_CONSTRAINT_FOREIGNKEY
	));

	Ok(())
}

#[tokio::test]
async fn test_model_chat_bmc_get_and_update_missing_row() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let id = Id::from(Uuid::now_v7());

	// -- Exec
	let missing = ChatBmc::get(&mm, id).await;
	let count = ChatBmc::update(
		&mm,
		id,
		ChatForUpdate {
			title: Some("Missing".into()),
			..Default::default()
		},
	)
	.await?;

	// -- Check
	assert!(matches!(missing, Err(Error::Custom(message)) if message == format!("Chat {id} not found")));
	assert_eq!(count, 0);

	Ok(())
}

#[tokio::test]
async fn test_model_message_bmc_list_for_chat_order_and_limit() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let chat_id = create_chat(&mm, "Selected").await?;
	let other_chat_id = create_chat(&mm, "Other").await?;
	let mut ids = [Id::from(Uuid::now_v7()), Id::from(Uuid::now_v7()), Id::from(Uuid::now_v7())];
	ids.sort_unstable();
	let [later, first, second] = ids;
	let same_time = EpochUs::from(100);
	for (id, parent, ctime) in [
		(second, chat_id, same_time),
		(Id::from(Uuid::now_v7()), other_chat_id, same_time),
		(later, chat_id, EpochUs::from(101)),
		(first, chat_id, same_time),
	] {
		mm.db()
			.run(move |db| {
				db.exec(
					"INSERT INTO message (id, chat_id, ctime, mtime, author, content)
					 VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
					(id, parent, ctime, Author::User, "Fixture"),
				)
			})
			.await?;
	}

	// -- Exec
	let all = MessageBmc::list_for_chat(&mm, chat_id, None).await?;
	let limited = MessageBmc::list_for_chat(&mm, chat_id, Some(1)).await?;
	let empty = MessageBmc::list_for_chat(&mm, chat_id, Some(0)).await?;

	// -- Check
	let actual_ids: Vec<_> = all.iter().map(|message| message.id).collect();
	assert_eq!(actual_ids, [first, second, later]);
	assert_eq!(limited.len(), 1);
	assert_eq!(limited.first().ok_or("Should return one message")?.id, first);
	assert!(empty.is_empty());

	Ok(())
}

#[tokio::test]
async fn test_model_bmc_update_empty_patch_leaves_rows_unchanged() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let chat_id = create_chat(&mm, "Original").await?;
	let message_id = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::User,
			content: "Original message".into(),
		},
	)
	.await?;
	let chat_before = ChatBmc::get(&mm, chat_id).await?;
	let message_before = MessageBmc::get(&mm, message_id).await?;

	// -- Exec
	let chat_count = ChatBmc::update(&mm, chat_id, ChatForUpdate::default()).await?;
	let message_count = MessageBmc::update(&mm, message_id, MessageForUpdate::default()).await?;
	let chat_after = ChatBmc::get(&mm, chat_id).await?;
	let message_after = MessageBmc::get(&mm, message_id).await?;

	// -- Check
	assert_eq!(chat_count, 0);
	assert_eq!(message_count, 0);
	assert_eq!(chat_after.title, chat_before.title);
	assert_eq!(chat_after.mtime, chat_before.mtime);
	assert_eq!(message_after.content, message_before.content);
	assert_eq!(message_after.mtime, message_before.mtime);

	Ok(())
}

#[test]
fn test_model_author_sqlite_value_preserves_stored_labels() -> Result<()> {
	// -- Setup & Fixtures
	let conn = rusqlite::Connection::open_in_memory()?;

	// -- Exec & Check
	for (author, label) in [(Author::User, "user"), (Author::Ai, "ai")] {
		let encoded: String = conn.query_row("SELECT ?1", [author], |row| row.get(0))?;
		let decoded: Author = conn.query_row("SELECT ?1", [label], |row| row.get(0))?;
		assert_eq!(encoded, label);
		assert_eq!(decoded, author);
	}

	Ok(())
}

#[tokio::test]
async fn test_model_subscribe_changes_reports_committed_rows() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	dev_seed_db(&mm).await?;
	let mut changes = mm.subscribe_changes();
	let writer = mm.clone();
	let mut other_changes = writer.subscribe_changes();
	assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));

	// -- Exec & Check
	let chat_id = create_chat(&writer, "Published chat").await?;
	assert_eq!(changes.try_recv()?, ModelChange::ChatCreated(chat_id));
	assert_eq!(other_changes.try_recv()?, ModelChange::ChatCreated(chat_id));
	assert_eq!(ChatBmc::get(&mm, chat_id).await?.title, "Published chat");

	ChatBmc::update(
		&writer,
		chat_id,
		ChatForUpdate {
			title: Some("Renamed chat".into()),
			..Default::default()
		},
	)
	.await?;
	assert_eq!(changes.try_recv()?, ModelChange::ChatUpdated(chat_id));
	assert_eq!(ChatBmc::get(&mm, chat_id).await?.title, "Renamed chat");

	let id = MessageBmc::create(
		&writer,
		MessageForCreate {
			chat_id,
			author: Author::User,
			content: "Published message".into(),
		},
	)
	.await?;
	assert_eq!(changes.try_recv()?, ModelChange::MessageCreated { id, chat_id });
	assert_eq!(MessageBmc::get(&mm, id).await?.content, "Published message");

	MessageBmc::update(
		&writer,
		id,
		MessageForUpdate {
			content: Some("Edited message".into()),
		},
	)
	.await?;
	assert_eq!(changes.try_recv()?, ModelChange::MessageUpdated { id, chat_id });
	assert_eq!(MessageBmc::get(&mm, id).await?.content, "Edited message");
	assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));

	drop(writer);
	drop(mm);
	assert!(matches!(changes.try_recv(), Err(TryRecvError::Closed)));

	Ok(())
}

#[tokio::test]
async fn test_model_subscribe_changes_skips_failed_and_zero_row_writes() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let chat_id = create_chat(&mm, "Existing chat").await?;
	let message_id = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::Ai,
			content: "Existing message".into(),
		},
	)
	.await?;
	let missing_id = Id::from(Uuid::now_v7());
	let mut changes = mm.subscribe_changes();

	// -- Exec
	let rejected = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id: missing_id,
			author: Author::User,
			content: "Missing parent".into(),
		},
	)
	.await;
	let missing_chat = ChatBmc::update(
		&mm,
		missing_id,
		ChatForUpdate {
			title: Some("Not found".into()),
			..Default::default()
		},
	)
	.await?;
	let missing_message = MessageBmc::update(
		&mm,
		missing_id,
		MessageForUpdate {
			content: Some("Not found".into()),
		},
	)
	.await?;
	let empty_chat = ChatBmc::update(&mm, chat_id, ChatForUpdate::default()).await?;
	let empty_message = MessageBmc::update(&mm, message_id, MessageForUpdate::default()).await?;

	// -- Check
	assert!(matches!(
		rejected,
		Err(Error::Rusqlite(rusqlite::Error::SqliteFailure(err, _))) if err.extended_code.get() == SQLITE_CONSTRAINT_FOREIGNKEY
	));
	assert_eq!([missing_chat, missing_message, empty_chat, empty_message], [0; 4]);
	assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));

	Ok(())
}

#[tokio::test]
async fn test_model_started_write_publishes_after_waiter_is_cancelled() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new(Handle::current()).await?;
	let mut changes = mm.subscribe_changes();
	let writer = mm.clone();
	let id = Id::from(Uuid::now_v7());
	let (started_tx, mut started_rx) = new_mpsc_bounded_default("test-write-started");
	let (resume_tx, resume_rx) = mpsc::channel();
	let deadline = Duration::from_secs(5);

	// -- Exec
	let waiter = spawn(async move {
		writer
			.write(move |db| {
				started_tx.try_send(()).map_err(|_| "Start signal receiver dropped")?;
				resume_rx.recv().map_err(|_| "Write release sender dropped")?;
				let now = EpochUs::now()?;
				db.exec(
					"INSERT INTO chat (id, ctime, mtime, title) VALUES (?1, ?2, ?2, ?3)",
					(id, now, "Committed after cancellation"),
				)?;
				Ok(((), Some(ModelChange::ChatCreated(id))))
			})
			.await
	});
	timeout(deadline, started_rx.recv()).await??;
	waiter.abort();
	assert!(matches!(waiter.await, Err(error) if error.is_cancelled()));
	resume_tx.send(())?;

	// -- Check
	assert_eq!(timeout(deadline, changes.recv()).await??, ModelChange::ChatCreated(id));
	assert_eq!(ChatBmc::get(&mm, id).await?.title, "Committed after cancellation");
	drop(mm);
	assert!(matches!(
		timeout(deadline, changes.recv()).await?,
		Err(RecvError::Closed)
	));

	Ok(())
}

// -- Test Support

async fn create_chat(mm: &ModelManager, title: &str) -> Result<Id> {
	let id = ChatBmc::create(
		mm,
		ChatForCreate {
			title: title.into(),
			description: None,
		},
	)
	.await?;
	Ok(id)
}
