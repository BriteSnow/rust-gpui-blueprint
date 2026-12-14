//! Owns the message cache and limits model queries and events to the active conversation.

use crate::fmc::{MessageEvent, MessageFmc};
use crate::model::{Author, Id, Message, MessageForCreate, Result};
use crate::comp::Timer;
use gpui::{Context, Entity, Subscription, Task};
use std::time::Duration;

pub(super) const CHAT_INDICATOR_DELAY: Duration = Duration::from_millis(300);

/// Message data shared by the content subtree, scoped by the content view.
pub(super) struct ChatContentState {
	message_fmc: Entity<MessageFmc>,
	chat_id: Option<Id>,
	messages: Vec<Message>,
	status: PaneStatus,
	// Also advances on refresh, so an older reply cannot replace a newer snapshot.
	generation: u64,
	loading_timer: Option<Timer>,
	_subs: [Subscription; 1],
}

/// The current message query's display status.
pub(super) enum PaneStatus {
	Loading,
	Ready,
	Failed(String),
}

/// Constructor
impl ChatContentState {
	/// Listens for committed changes without involving the message list view.
	pub(super) fn new(message_fmc: Entity<MessageFmc>, cx: &mut Context<Self>) -> Self {
		let subscription = cx.subscribe(&message_fmc, |this, _, event: &MessageEvent, cx| {
			if matches!(event, MessageEvent::Resync)
				|| this.chat_id.is_some_and(|id| event.is_for_chat(id))
			{
				this.reload_messages(cx);
			}
		});

		Self {
			message_fmc,
			chat_id: None,
			messages: Vec::new(),
			status: PaneStatus::Ready,
			generation: 0,
			loading_timer: None,
			_subs: [subscription],
		}
	}
}

/// Accessors
impl ChatContentState {
	/// Returns the messages for the current query scope.
	pub(super) fn active_messages(&self) -> &[Message] {
		&self.messages
	}

	/// Returns the display status without starting a query.
	pub(super) fn messages_status(&self) -> &PaneStatus {
		&self.status
	}

	/// Returns whether the loading delay has elapsed.
	pub(super) fn show_loading(&self) -> bool {
		self.loading_timer.as_ref().is_some_and(Timer::is_elapsed)
	}
}

/// Conversation operations
impl ChatContentState {
	/// Discards the old snapshot and invalidates its outstanding requests.
	pub(super) fn set_chat(&mut self, chat_id: Option<Id>, cx: &mut Context<Self>) {
		if self.chat_id == chat_id {
			return;
		}

		self.chat_id = chat_id;
		self.generation += 1;
		self.loading_timer = None;
		self.messages.clear();
		self.status = PaneStatus::Ready;

		if chat_id.is_some() {
			self.reload_messages(cx);
		} else {
			cx.notify();
		}
	}

	/// Refreshes the current snapshot while keeping existing messages visible.
	pub(super) fn reload_messages(&mut self, cx: &mut Context<Self>) {
		let Some(chat_id) = self.chat_id else {
			return;
		};

		self.generation += 1;
		let generation = self.generation;
		self.status = PaneStatus::Loading;
		self.loading_timer = Some(Timer::new(CHAT_INDICATOR_DELAY, cx));
		let task = self.message_fmc.read(cx).list_for_chat(chat_id, None, cx);
		cx.notify();

		cx.spawn(async move |this, cx| {
			let result = task.await;
			let _ = this.update(cx, |state, cx| {
				if state.generation != generation {
					return;
				}

				state.loading_timer = None;
				state.status = match result {
					Ok(messages) => {
						state.messages = messages;
						PaneStatus::Ready
					}
					Err(error) => PaneStatus::Failed(error.to_string()),
				};
				cx.notify();
			});
		})
		.detach();
	}

	/// Sends an outgoing message; only committed model events update the cache.
	pub(super) fn send_message(&self, content: String, cx: &Context<Self>) -> Option<Task<Result<Id>>> {
		let chat_id = self.chat_id?;
		let input = MessageForCreate {
			chat_id,
			author: Author::User,
			content,
		};
		Some(self.message_fmc.read(cx).create(input, cx))
	}
}
