use super::{ChatEvent, ChatFmc, MessageEvent, MessageFmc};
use crate::model::{ModelChange, ModelChangeReceiver, ModelManager};
use gpui::{App, AppContext, Entity};

#[derive(Clone)]
pub struct FmcRegistry {
	pub chats: Entity<ChatFmc>,
	pub messages: Entity<MessageFmc>,
}

/// Constructor
impl FmcRegistry {
	pub fn new(app: &mut App, mm: ModelManager) -> Self {
		Self {
			chats: app.new(|_| ChatFmc::new(mm.clone())),
			messages: app.new(|_| MessageFmc::new(mm)),
		}
	}
}

/// Change events
impl FmcRegistry {
	pub fn spawn_event_bridge(&self, app: &mut App, changes: ModelChangeReceiver) {
		// Weak handles let the controllers drop their manager clones and close the channel.
		let chats = self.chats.downgrade();
		let messages = self.messages.downgrade();

		app.spawn(async move |cx| {
			while let Ok(change) = changes.recv().await {
				let result = cx.update(|app| match change {
					ModelChange::ChatCreated(id) => chats.update(app, |_, cx| cx.emit(ChatEvent::Created(id))),
					ModelChange::ChatUpdated(id) => chats.update(app, |_, cx| cx.emit(ChatEvent::Updated(id))),
					ModelChange::MessageCreated { id, chat_id } => {
						messages.update(app, |_, cx| cx.emit(MessageEvent::Created { id, chat_id }))
					}
					ModelChange::MessageUpdated { id, chat_id } => {
						messages.update(app, |_, cx| cx.emit(MessageEvent::Updated { id, chat_id }))
					}
				});
				if result.is_err() {
					break;
				}
			}
		})
		.detach();
	}
}
