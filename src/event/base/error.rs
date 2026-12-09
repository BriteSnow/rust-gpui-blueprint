use derive_more::Display;

/// Result returned by event-base channel operations.
pub type EventBaseResult<T> = core::result::Result<T, EventBaseError>;

/// A channel configuration error or peer-disconnection signal.
#[non_exhaustive]
#[derive(Debug, Display)]
pub enum EventBaseError {
	/// A bounded channel was requested with zero capacity.
	#[display("invalid capacity {capacity} for channel `{name}`")]
	InvalidCapacity { name: &'static str, capacity: usize },

	/// Sending failed because the receiver disconnected.
	#[display("channel `{name}` receiver disconnected")]
	TxDisconnected { name: &'static str },

	/// Receiving failed because every sender disconnected and the queue is empty.
	#[display("channel `{name}` sender disconnected")]
	RxDisconnected { name: &'static str },
}

/// Error classification
impl EventBaseError {
	/// Returns whether this error signals peer disconnection.
	#[allow(unused)]
	pub fn is_disconnected(&self) -> bool {
		matches!(self, Self::TxDisconnected { .. } | Self::RxDisconnected { .. })
	}
}

impl std::error::Error for EventBaseError {}
