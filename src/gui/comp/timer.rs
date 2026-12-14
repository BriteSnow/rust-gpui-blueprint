//! A state-only timer that notifies its owning GPUI entity when its duration
//! elapses. Dropping it cancels the pending notification.

use std::time::{Duration, Instant};

use gpui::{Context, Task};

/// A timer that notifies its owning entity when the duration elapses.
/// Dropping the timer cancels its pending notification.
pub struct Timer {
	deadline: Instant,
	_task: Task<()>,
}

impl Timer {
	pub fn new<T: 'static>(duration: Duration, cx: &mut Context<T>) -> Self {
		let deadline = Instant::now() + duration;
		let wait = cx.background_executor().timer(duration);
		let task = cx.spawn(async move |owner, cx| {
			wait.await;
			let _ = owner.update(cx, |_owner, cx| {
				cx.notify();
			});
		});

		Self {
			deadline,
			_task: task,
		}
	}

	pub fn is_elapsed(&self) -> bool {
		Instant::now() >= self.deadline
	}
}
