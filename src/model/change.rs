use crate::model::Id;
use async_channel::{Receiver, Sender};
use std::sync::{Mutex, PoisonError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelChange {
	ChatCreated(Id),
	ChatUpdated(Id),
	MessageCreated { id: Id, chat_id: Id },
	MessageUpdated { id: Id, chat_id: Id },
}

pub type ModelChangeReceiver = Receiver<ModelChange>;

#[derive(Default)]
pub(super) struct ChangeBus {
	subscribers: Mutex<Vec<Sender<ModelChange>>>,
}

/// Live subscriptions and nonblocking publication
impl ChangeBus {
	pub(super) fn subscribe(&self) -> ModelChangeReceiver {
		let (sender, receiver) = async_channel::unbounded();
		let mut subscribers = self.subscribers.lock().unwrap_or_else(PoisonError::into_inner);
		subscribers.retain(|sender| !sender.is_closed());
		subscribers.push(sender);
		receiver
	}

	pub(super) fn publish(&self, change: ModelChange) {
		let mut subscribers = self.subscribers.lock().unwrap_or_else(PoisonError::into_inner);
		subscribers.retain(|sender| sender.try_send(change).is_ok());
	}
}
