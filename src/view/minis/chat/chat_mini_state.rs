pub(super) struct ChatMiniState {
	active_chat_id: ChatId,
	chats: Vec<ChatRecord>,
}

pub(super) type ChatId = &'static str;

pub(super) struct ChatRecord {
	pub(super) id: ChatId,
	pub(super) title: &'static str,
	messages: &'static [&'static str],
}

/// Sample conversations
impl Default for ChatMiniState {
	fn default() -> Self {
		Self {
			active_chat_id: "design-review",
			chats: vec![
				ChatRecord {
					id: "design-review",
					title: "Design review",
					messages: &[
						"How does the new layout look?",
						"The sidebar and message pane feel balanced. Let's keep the composer at the bottom so it stays easy to find.",
						"Agreed. Let's go with that.",
					],
				},
				ChatRecord {
					id: "project-notes",
					title: "Project notes",
					messages: &[
						"Can we keep the project decisions in one place?",
						"Yes. I'll add a short summary after each review.",
					],
				},
				ChatRecord {
					id: "ideas",
					title: "Ideas",
					messages: &[
						"What if we let people pin their favorite chats?",
						"Let's sketch how that would look in the sidebar.",
					],
				},
				ChatRecord {
					id: "weekly-sync",
					title: "Weekly sync",
					messages: &[
						"What's on the agenda for this week?",
						"Let's review the open tasks and agree on Friday's priorities.",
					],
				},
			],
		}
	}
}

/// Accessors
impl ChatMiniState {
	pub(super) fn active_chat_id(&self) -> ChatId {
		self.active_chat_id
	}

	pub(super) fn chats(&self) -> &[ChatRecord] {
		&self.chats
	}

	pub(super) fn active_messages(&self) -> &'static [&'static str] {
		self.chats
			.iter()
			.find(|chat| chat.id == self.active_chat_id)
			.map_or(&[], |chat| chat.messages)
	}
}

/// Selection
impl ChatMiniState {
	/// Returns whether the active chat changed.
	pub(super) fn select_chat(&mut self, id: ChatId) -> bool {
		if self.active_chat_id == id || !self.chats.iter().any(|chat| chat.id == id) {
			return false;
		}

		self.active_chat_id = id;
		true
	}
}
