use crate::model::Id;
use tokio::sync::broadcast;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelChange {
	ChatCreated(Id),
	ChatUpdated(Id),
	MessageCreated { id: Id, chat_id: Id },
	MessageUpdated { id: Id, chat_id: Id },
}

pub type ModelChangeReceiver = broadcast::Receiver<ModelChange>;

const CHANGE_BUS_CAPACITY: usize = 1024;

pub(super) struct ChangeBus {
	tx: broadcast::Sender<ModelChange>,
}

/// Live subscriptions and nonblocking publication
impl ChangeBus {
	pub(super) fn new() -> Self {
		let (tx, _rx) = broadcast::channel(CHANGE_BUS_CAPACITY);
		Self { tx }
	}

	pub(super) fn subscribe(&self) -> ModelChangeReceiver {
		self.tx.subscribe()
	}

	/// Does not wait for receiver capacity. A send with no subscribers is ignored.
	pub(super) fn publish(&self, change: ModelChange) {
		let _ = self.tx.send(change);
	}
}

// region:    --- Tests

#[cfg(test)]
mod tests {
	type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

	use super::*;
	use tokio::sync::broadcast::error::TryRecvError;
	use uuid::Uuid;

	#[test]
	fn test_model_change_bus_publish_reports_lag_and_preserves_delivery() -> Result<()> {
		// -- Setup & Fixtures
		let bus = ChangeBus::new();
		let mut slow = bus.subscribe();
		let mut current = bus.subscribe();
		let skipped = 3;
		let published = CHANGE_BUS_CAPACITY + skipped;
		let change_at = |index: usize| ModelChange::ChatCreated(Id::from(Uuid::from_u128(index as u128)));

		// -- Exec & Check
		for index in 0..published {
			let change = change_at(index);
			bus.publish(change);
			assert_eq!(current.try_recv()?, change);
		}

		// -- Check
		assert!(matches!(
			slow.try_recv(),
			Err(TryRecvError::Lagged(count)) if count == skipped as u64
		));
		for index in skipped..published {
			assert_eq!(slow.try_recv()?, change_at(index));
		}
		assert!(matches!(slow.try_recv(), Err(TryRecvError::Empty)));
		assert!(matches!(current.try_recv(), Err(TryRecvError::Empty)));

		let next = change_at(published);
		bus.publish(next);
		assert_eq!(slow.try_recv()?, next);
		assert_eq!(current.try_recv()?, next);

		Ok(())
	}

	#[test]
	fn test_model_change_bus_publish_without_subscribers() -> Result<()> {
		// -- Setup & Fixtures
		let bus = ChangeBus::new();
		let id = Id::from(Uuid::now_v7());

		// -- Exec
		bus.publish(ModelChange::ChatCreated(id));
		let mut changes = bus.subscribe();

		// -- Check
		assert!(matches!(changes.try_recv(), Err(TryRecvError::Empty)));
		let next = ModelChange::ChatUpdated(id);
		bus.publish(next);
		assert_eq!(changes.try_recv()?, next);

		Ok(())
	}
}

// endregion: --- Tests
