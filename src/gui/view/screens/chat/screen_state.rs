use crate::fmc::{ChatEvent, ChatFmc, MessageEvent, MessageFmc};
use crate::model::{Chat, Id, Message, Result};
use gpui::{Context, Entity, Subscription};

pub(super) struct ChatScreenState {
	chat_fmc: Entity<ChatFmc>,
	message_fmc: Entity<MessageFmc>,
	active_chat_id: Option<Id>,
	chats: Query<Chat>,
	messages: Query<Message>,
	_chat_subscription: Subscription,
	_message_subscription: Subscription,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) enum PaneStatus {
	Loading,
	#[default]
	Ready,
	Failed(String),
}

/// Sample conversations
impl ChatScreenState {
	pub(super) fn new(chat_fmc: Entity<ChatFmc>, message_fmc: Entity<MessageFmc>, cx: &mut Context<Self>) -> Self {
		let chat_subscription = cx.subscribe(&chat_fmc, |this, _, event: &ChatEvent, cx| {
			if matches!(event, ChatEvent::Resync) {
				this.chats.reset();
			}
			this.reload_chats(cx);
		});
		let message_subscription = cx.subscribe(&message_fmc, |this, _, event: &MessageEvent, cx| {
			if matches!(event, MessageEvent::Resync) {
				this.messages.reset();
				this.reload_messages(cx);
			} else if this.active_chat_id.is_some_and(|id| event.is_for_chat(id)) {
				this.reload_messages(cx);
			}
		});
		let mut state = Self {
			chat_fmc,
			message_fmc,
			active_chat_id: None,
			chats: Query::default(),
			messages: Query::default(),
			_chat_subscription: chat_subscription,
			_message_subscription: message_subscription,
		};
		state.reload_chats(cx);
		state
	}
}

/// Accessors
impl ChatScreenState {
	pub(super) fn active_chat_id(&self) -> Option<Id> {
		self.active_chat_id
	}

	pub(super) fn chats(&self) -> &[Chat] {
		&self.chats.rows
	}

	pub(super) fn chats_status(&self) -> &PaneStatus {
		&self.chats.status
	}

	pub(super) fn active_messages(&self) -> &[Message] {
		&self.messages.rows
	}

	pub(super) fn messages_status(&self) -> &PaneStatus {
		&self.messages.status
	}
}

/// Selection
impl ChatScreenState {
	/// Returns whether the active chat changed.
	pub(super) fn select_chat(&mut self, id: Id, cx: &mut Context<Self>) -> bool {
		if self.active_chat_id == Some(id) || !self.chats.rows.iter().any(|chat| chat.id == id) {
			return false;
		}

		self.set_active_chat(Some(id), cx);
		true
	}
}

/// Queries
impl ChatScreenState {
	pub(super) fn reload_chats(&mut self, cx: &mut Context<Self>) {
		let generation = self.chats.begin();
		let task = self.chat_fmc.read(cx).list(None, cx);
		cx.notify();

		cx.spawn(async move |this, cx| {
			let result = task.await;
			let _ = this.update(cx, |state, cx| {
				if !state.chats.finish(generation, result) {
					return;
				}

				if state.chats.status == PaneStatus::Ready {
					let active_chat_id = state
						.active_chat_id
						.filter(|id| state.chats.rows.iter().any(|chat| chat.id == *id))
						.or_else(|| state.chats.rows.first().map(|chat| chat.id));
					if active_chat_id != state.active_chat_id {
						state.set_active_chat(active_chat_id, cx);
						return;
					}
				}

				cx.notify();
			});
		})
		.detach();
	}

	pub(super) fn reload_messages(&mut self, cx: &mut Context<Self>) {
		let Some(chat_id) = self.active_chat_id else {
			return;
		};

		let generation = self.messages.begin();
		let task = self.message_fmc.read(cx).list_for_chat(chat_id, None, cx);
		cx.notify();

		cx.spawn(async move |this, cx| {
			let result = task.await;
			let _ = this.update(cx, |state, cx| {
				if state.messages.finish(generation, result) {
					cx.notify();
				}
			});
		})
		.detach();
	}
}

// region:    --- Support

/// Selection changes and request invalidation
impl ChatScreenState {
	fn set_active_chat(&mut self, id: Option<Id>, cx: &mut Context<Self>) {
		self.active_chat_id = id;
		self.messages.reset();

		if id.is_some() {
			self.reload_messages(cx);
		} else {
			cx.notify();
		}
	}
}

struct Query<T> {
	rows: Vec<T>,
	status: PaneStatus,
	generation: u64,
}

/// Initial query state
impl<T> Default for Query<T> {
	fn default() -> Self {
		Self {
			rows: Vec::new(),
			status: PaneStatus::Ready,
			generation: 0,
		}
	}
}

/// Request lifecycle
impl<T> Query<T> {
	fn reset(&mut self) {
		self.generation += 1;
		self.rows.clear();
		self.status = PaneStatus::Ready;
	}

	fn begin(&mut self) -> u64 {
		self.generation += 1;
		self.status = PaneStatus::Loading;
		self.generation
	}

	fn finish(&mut self, generation: u64, result: Result<Vec<T>>) -> bool {
		if generation != self.generation {
			return false;
		}

		self.status = match result {
			Ok(rows) => {
				self.rows = rows;
				PaneStatus::Ready
			}
			Err(error) => PaneStatus::Failed(error.to_string()),
		};
		true
	}
}

// endregion: --- Support

// region:    --- Tests
