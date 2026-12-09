#![allow(unused)]
//! Asynchronous multi-producer, single-consumer channels.

use super::{EventBaseError, EventBaseResult};
use crate::event::base::DEFAULT_CAPACITY;
use crossfire::{AsyncRx, MAsyncTx, TryRecvError, TrySendError, mpsc as crossfire_mpsc};

/// Multi-producer sender. Cloning does not require cloning the message type.
pub struct MpscTx<T: Send + 'static> {
	inner: Tx<T>,
	name: &'static str,
}

/// Single-consumer receiver.
pub struct MpscRx<T: Send + 'static> {
	inner: Rx<T>,
	name: &'static str,
}

// region:    --- Factories

/// Creates a bounded asynchronous MPSC channel with [`DEFAULT_CAPACITY`].
pub fn new_mpsc_bounded_default<T: Send + 'static>(name: &'static str) -> (MpscTx<T>, MpscRx<T>) {
	make_mpsc_bounded(name, DEFAULT_CAPACITY)
}

/// Creates a bounded asynchronous MPSC channel. Zero capacity is invalid.
pub fn new_mpsc_bounded<T: Send + 'static>(
	name: &'static str,
	capacity: usize,
) -> EventBaseResult<(MpscTx<T>, MpscRx<T>)> {
	if capacity == 0 {
		return Err(EventBaseError::InvalidCapacity { name, capacity });
	}

	Ok(make_mpsc_bounded(name, capacity))
}

/// Creates an unbounded asynchronous MPSC channel.
pub fn new_mpsc_unbounded<T: Send + 'static>(name: &'static str) -> (MpscTx<T>, MpscRx<T>) {
	let (tx, rx) = crossfire_mpsc::unbounded_async::<T>();
	(
		MpscTx {
			inner: Tx::Unbounded(tx.into()),
			name,
		},
		MpscRx {
			inner: Rx::Unbounded(rx),
			name,
		},
	)
}

// endregion: --- Factories

/// Sender operations
impl<T: Send + 'static> MpscTx<T> {
	/// Returns the diagnostic channel name.
	pub fn name(&self) -> &'static str {
		self.name
	}

	/// Returns whether the receiver has disconnected.
	pub fn is_disconnected(&self) -> bool {
		match &self.inner {
			Tx::Bounded(tx) => tx.is_disconnected(),
			Tx::Unbounded(tx) => tx.is_disconnected(),
		}
	}

	/// Sends a message, waiting for capacity on a bounded channel.
	///
	/// A disconnected receiver returns [`EventBaseError::TxDisconnected`] without
	/// recovering the message. Cancelling the future leaves delivery unspecified.
	/// Use a movable pinned owner such as `Pin<Box<T>>` for a `!Unpin` payload.
	pub async fn send(&self, message: T) -> EventBaseResult<()>
	where
		T: Unpin,
	{
		let result = match &self.inner {
			Tx::Bounded(tx) => tx.send(message).await,
			Tx::Unbounded(tx) => tx.send(message).await,
		};
		result.map_err(|_| EventBaseError::TxDisconnected { name: self.name })
	}

	/// Sends without waiting, returning the original message only if the channel is full.
	///
	/// A disconnected receiver returns [`EventBaseError::TxDisconnected`].
	pub fn try_send(&self, message: T) -> EventBaseResult<Option<T>> {
		let result = match &self.inner {
			Tx::Bounded(tx) => tx.try_send(message),
			Tx::Unbounded(tx) => tx.try_send(message),
		};
		match result {
			Ok(()) => Ok(None),
			Err(TrySendError::Full(message)) => Ok(Some(message)),
			Err(TrySendError::Disconnected(_)) => Err(EventBaseError::TxDisconnected { name: self.name }),
		}
	}
}

/// Receiver operations
impl<T: Send + 'static> MpscRx<T> {
	/// Returns the diagnostic channel name.
	pub fn name(&self) -> &'static str {
		self.name
	}

	/// Returns whether all senders have disconnected. Queued messages may remain.
	pub fn is_disconnected(&self) -> bool {
		match &self.inner {
			Rx::Bounded(rx) => rx.is_disconnected(),
			Rx::Unbounded(rx) => rx.is_disconnected(),
		}
	}

	/// Receives the next message, waiting if the channel is empty.
	///
	/// Returns [`EventBaseError::RxDisconnected`] once all senders disconnect and
	/// the queue is drained.
	pub async fn recv(&mut self) -> EventBaseResult<T> {
		let result = match &mut self.inner {
			Rx::Bounded(rx) => rx.recv().await,
			Rx::Unbounded(rx) => rx.recv().await,
		};
		result.map_err(|_| EventBaseError::RxDisconnected { name: self.name })
	}

	/// Receives without waiting. Returns `None` if the channel is empty but connected.
	pub fn try_recv(&mut self) -> EventBaseResult<Option<T>> {
		let result = match &mut self.inner {
			Rx::Bounded(rx) => rx.try_recv(),
			Rx::Unbounded(rx) => rx.try_recv(),
		};
		match result {
			Ok(message) => Ok(Some(message)),
			Err(TryRecvError::Empty) => Ok(None),
			Err(TryRecvError::Disconnected) => Err(EventBaseError::RxDisconnected { name: self.name }),
		}
	}
}

/// Clones the producer handle without cloning any queued messages.
impl<T: Send + 'static> Clone for MpscTx<T> {
	fn clone(&self) -> Self {
		let inner = match &self.inner {
			Tx::Bounded(tx) => Tx::Bounded(tx.clone()),
			Tx::Unbounded(tx) => Tx::Unbounded(tx.clone()),
		};
		Self { inner, name: self.name }
	}
}

// region:    --- Support

fn make_mpsc_bounded<T: Send + 'static>(name: &'static str, capacity: usize) -> (MpscTx<T>, MpscRx<T>) {
	let (tx, rx) = crossfire_mpsc::bounded_async::<T>(capacity);
	(
		MpscTx {
			inner: Tx::Bounded(tx),
			name,
		},
		MpscRx {
			inner: Rx::Bounded(rx),
			name,
		},
	)
}

enum Tx<T: Send + 'static> {
	Bounded(MAsyncTx<crossfire_mpsc::Array<T>>),
	Unbounded(MAsyncTx<crossfire_mpsc::List<T>>),
}

enum Rx<T: Send + 'static> {
	Bounded(AsyncRx<crossfire_mpsc::Array<T>>),
	Unbounded(AsyncRx<crossfire_mpsc::List<T>>),
}

// endregion: --- Support

// region:    --- Tests

#[cfg(test)]
mod tests {
	use super::*;
	use tokio::test as tokio_test;

	#[tokio_test]
	async fn test_mpsc_bounded_backpressure_and_disconnection() -> EventBaseResult<()> {
		let (tx, mut rx) = new_mpsc_bounded("bounded-test", 1)?;

		assert_eq!(rx.try_recv()?, None);
		tx.send(1).await?;
		assert_eq!(tx.try_send(2)?, Some(2));
		assert_eq!(rx.recv().await?, 1);
		drop(rx);

		assert!(matches!(
			tx.try_send(3),
			Err(EventBaseError::TxDisconnected { name: "bounded-test" })
		));
		Ok(())
	}

	#[tokio_test]
	async fn test_mpsc_unbounded_drains_after_disconnect() -> EventBaseResult<()> {
		let (tx, mut rx) = new_mpsc_unbounded("unbounded-test");
		let other_tx = tx.clone();

		assert_eq!(rx.try_recv()?, None);
		assert_eq!(tx.try_send(1)?, None);
		drop(tx);
		assert!(!rx.is_disconnected());
		assert_eq!(other_tx.try_send(2)?, None);
		drop(other_tx);

		assert_eq!(rx.recv().await?, 1);
		assert_eq!(rx.try_recv()?, Some(2));
		assert!(matches!(
			rx.recv().await,
			Err(EventBaseError::RxDisconnected { name: "unbounded-test" })
		));
		Ok(())
	}
}

// endregion: --- Tests
