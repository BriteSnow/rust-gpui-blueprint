use crate::model::{Author, ChatBmc, ChatForCreate, MessageBmc, MessageForCreate, ModelManager, Result};

// region:    --- Types

struct DemoChat {
	title: &'static str,
	messages: &'static [DemoMessage],
}

struct DemoMessage {
	author: Author,
	content: &'static str,
}

// endregion: --- Types

/// Seeds the demo conversations. Call once per fresh demo database.
pub async fn dev_seed_db(mm: &ModelManager) -> Result<()> {
	for chat in DEMO_CHATS {
		let chat_id = ChatBmc::create(
			mm,
			ChatForCreate {
				title: chat.title.into(),
				description: None,
			},
		)
		.await?;

		for message in chat.messages {
			MessageBmc::create(
				mm,
				MessageForCreate {
					chat_id,
					author: message.author,
					content: message.content.into(),
				},
			)
			.await?;
		}
	}

	Ok(())
}

// region:    --- Support

const DEMO_CHATS: &[DemoChat] = &[
	DemoChat {
		title: "Design review",
		messages: &[
			DemoMessage {
				author: Author::User,
				content: "How does the new layout look?",
			},
			DemoMessage {
				author: Author::Ai,
				content: "The sidebar and message pane feel balanced. Let's keep the composer at the bottom so it stays easy to find.",
			},
			DemoMessage {
				author: Author::User,
				content: "Agreed. Let's go with that.",
			},
		],
	},
	DemoChat {
		title: "Project notes",
		messages: &[
			DemoMessage {
				author: Author::User,
				content: "Can we keep the project decisions in one place?",
			},
			DemoMessage {
				author: Author::Ai,
				content: "Yes. I'll add a short summary after each review.",
			},
		],
	},
	DemoChat {
		title: "Ideas",
		messages: &[
			DemoMessage {
				author: Author::User,
				content: "What if we let people pin their favorite chats?",
			},
			DemoMessage {
				author: Author::Ai,
				content: "Let's sketch how that would look in the sidebar.",
			},
		],
	},
	DemoChat {
		title: "Weekly sync",
		messages: &[
			DemoMessage {
				author: Author::User,
				content: "What's on the agenda for this week?",
			},
			DemoMessage {
				author: Author::Ai,
				content: "Let's review the open tasks and agree on Friday's priorities.",
			},
		],
	},
];

// endregion: --- Support

// region:    --- Tests

#[cfg(test)]
mod tests {
	type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>; // For tests.

	use super::*;
	use tokio::runtime::Handle;

	#[tokio::test]
	async fn test_store_dev_seed_db_sidebar_order() -> Result<()> {
		// -- Setup & Fixtures
		let mm = ModelManager::new(Handle::current()).await?;

		// -- Exec
		dev_seed_db(&mm).await?;
		let chats = ChatBmc::list(&mm, None).await?;

		// -- Check
		let titles: Vec<&str> = chats.iter().map(|chat| chat.title.as_str()).collect();
		assert_eq!(titles, ["Design review", "Project notes", "Ideas", "Weekly sync"]);
		assert!(chats.iter().all(|chat| chat.description.is_none()));

		Ok(())
	}

	#[tokio::test]
	async fn test_store_dev_seed_db_message_fixtures() -> Result<()> {
		// -- Setup & Fixtures
		let mm = ModelManager::new(Handle::current()).await?;
		let design_review = [
			(Author::User, "How does the new layout look?"),
			(
				Author::Ai,
				"The sidebar and message pane feel balanced. Let's keep the composer at the bottom so it stays easy to find.",
			),
			(Author::User, "Agreed. Let's go with that."),
		];
		let project_notes = [
			(Author::User, "Can we keep the project decisions in one place?"),
			(Author::Ai, "Yes. I'll add a short summary after each review."),
		];
		let ideas = [
			(Author::User, "What if we let people pin their favorite chats?"),
			(Author::Ai, "Let's sketch how that would look in the sidebar."),
		];
		let weekly_sync = [
			(Author::User, "What's on the agenda for this week?"),
			(
				Author::Ai,
				"Let's review the open tasks and agree on Friday's priorities.",
			),
		];
		let expected: [(&str, &[(Author, &str)]); 4] = [
			("Design review", &design_review),
			("Project notes", &project_notes),
			("Ideas", &ideas),
			("Weekly sync", &weekly_sync),
		];

		// -- Exec
		dev_seed_db(&mm).await?;
		let chats = ChatBmc::list(&mm, None).await?;

		// -- Check
		assert_eq!(chats.len(), expected.len());
		for (chat, (title, expected_messages)) in chats.iter().zip(expected) {
			assert_eq!(chat.title, title);
			let messages = MessageBmc::list_for_chat(&mm, chat.id, None).await?;
			let actual: Vec<(Author, &str)> = messages
				.iter()
				.map(|message| (message.author, message.content.as_str()))
				.collect();
			assert_eq!(actual, expected_messages);
		}

		Ok(())
	}
}

// endregion: --- Tests
