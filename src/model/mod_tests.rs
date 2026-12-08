type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

use super::*;
use rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY;
use uuid::Uuid;

#[test]
fn test_model_chat_bmc_update_preserves_creation_fields() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new()?;
	let id = create_chat(&mm, "Original")?;
	let before = ChatBmc::get(&mm, id)?;

	// -- Exec
	let count = ChatBmc::update(
		&mm,
		id,
		ChatForUpdate {
			title: Some("Renamed".into()),
			..Default::default()
		},
	)?;
	let after = ChatBmc::get(&mm, id)?;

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

#[test]
fn test_model_message_bmc_update_preserves_chat_and_author() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new()?;
	let chat_id = create_chat(&mm, "Conversation")?;
	let id = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::Ai,
			content: "Original".into(),
		},
	)?;
	let before = MessageBmc::get(&mm, id)?;

	// -- Exec
	let count = MessageBmc::update(
		&mm,
		id,
		MessageForUpdate {
			content: Some("Edited".into()),
		},
	)?;
	let after = MessageBmc::get(&mm, id)?;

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

#[test]
fn test_model_message_bmc_create_rejects_missing_chat() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new()?;
	let chat_id = Id::from(Uuid::now_v7());

	// -- Exec
	let result = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::User,
			content: "No parent".into(),
		},
	);

	// -- Check
	assert!(matches!(
		result,
		Err(Error::Rusqlite(rusqlite::Error::SqliteFailure(err, _))) if err.extended_code == SQLITE_CONSTRAINT_FOREIGNKEY
	));

	Ok(())
}

#[test]
fn test_model_chat_bmc_get_and_update_missing_row() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new()?;
	let id = Id::from(Uuid::now_v7());

	// -- Exec
	let missing = ChatBmc::get(&mm, id);
	let count = ChatBmc::update(
		&mm,
		id,
		ChatForUpdate {
			title: Some("Missing".into()),
			..Default::default()
		},
	)?;

	// -- Check
	assert!(matches!(missing, Err(Error::Custom(message)) if message == format!("Chat {id} not found")));
	assert_eq!(count, 0);

	Ok(())
}

#[test]
fn test_model_message_bmc_list_for_chat_order_and_limit() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new()?;
	let chat_id = create_chat(&mm, "Selected")?;
	let other_chat_id = create_chat(&mm, "Other")?;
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
		mm.store().insert_message(
			MessageForCreate {
				chat_id: parent,
				author: Author::User,
				content: "Fixture".into(),
			},
			id,
			ctime,
		)?;
	}

	// -- Exec
	let all = MessageBmc::list_for_chat(&mm, chat_id, None)?;
	let limited = MessageBmc::list_for_chat(&mm, chat_id, Some(1))?;
	let empty = MessageBmc::list_for_chat(&mm, chat_id, Some(0))?;

	// -- Check
	let actual_ids: Vec<_> = all.iter().map(|message| message.id).collect();
	assert_eq!(actual_ids, [first, second, later]);
	assert_eq!(limited.len(), 1);
	assert_eq!(limited.first().ok_or("Should return one message")?.id, first);
	assert!(empty.is_empty());

	Ok(())
}

#[test]
fn test_model_bmc_update_empty_patch_leaves_rows_unchanged() -> Result<()> {
	// -- Setup & Fixtures
	let mm = ModelManager::new()?;
	let chat_id = create_chat(&mm, "Original")?;
	let message_id = MessageBmc::create(
		&mm,
		MessageForCreate {
			chat_id,
			author: Author::User,
			content: "Original message".into(),
		},
	)?;
	let chat_before = ChatBmc::get(&mm, chat_id)?;
	let message_before = MessageBmc::get(&mm, message_id)?;

	// -- Exec
	let chat_count = ChatBmc::update(&mm, chat_id, ChatForUpdate::default())?;
	let message_count = MessageBmc::update(&mm, message_id, MessageForUpdate::default())?;
	let chat_after = ChatBmc::get(&mm, chat_id)?;
	let message_after = MessageBmc::get(&mm, message_id)?;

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

// -- Test Support

fn create_chat(mm: &ModelManager, title: &str) -> Result<Id> {
	let id = ChatBmc::create(
		mm,
		ChatForCreate {
			title: title.into(),
			description: None,
		},
	)?;
	Ok(id)
}
