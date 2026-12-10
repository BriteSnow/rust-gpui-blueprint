use super::{ChatEvent, ChatFmc, MessageEvent, MessageFmc};
use crate::model::{ModelChange, ModelChangeReceiver, ModelManager};
use gpui::{App, AppContext, Entity};
use tokio::sync::broadcast::error::RecvError;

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
	/// Forwards model changes to the corresponding controller as GPUI events.
	/// If the receiver lags, the skipped changes could belong to either controller,
	/// so both are asked to resync instead of relying on an incomplete event stream.
	pub fn spawn_event_bridge(&self, app: &mut App, mut changes: ModelChangeReceiver) {
		// Weak handles let the controllers drop their manager clones and close the channel.
		let chats = self.chats.downgrade();
		let messages = self.messages.downgrade();

		app.spawn(async move |cx| {
			loop {
				let change = match changes.recv().await {
					Ok(change) => Some(change),
					Err(RecvError::Lagged(_)) => None,
					Err(RecvError::Closed) => break,
				};

				// -- Dispatch on the GPUI app context
				let result = cx.update(|app| match change {
					Some(ModelChange::ChatCreated(id)) => chats.update(app, |_, cx| cx.emit(ChatEvent::Created(id))),
					Some(ModelChange::ChatUpdated(id)) => chats.update(app, |_, cx| cx.emit(ChatEvent::Updated(id))),
					Some(ModelChange::MessageCreated { id, chat_id }) => {
						messages.update(app, |_, cx| cx.emit(MessageEvent::Created { id, chat_id }))
					}
					Some(ModelChange::MessageUpdated { id, chat_id }) => {
						messages.update(app, |_, cx| cx.emit(MessageEvent::Updated { id, chat_id }))
					}
					None => {
						let chat_result = chats.update(app, |_, cx| cx.emit(ChatEvent::Resync));
						let message_result = messages.update(app, |_, cx| cx.emit(MessageEvent::Resync));
						// A dropped controller does not invalidate delivery to the other one.
						chat_result.or(message_result)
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
