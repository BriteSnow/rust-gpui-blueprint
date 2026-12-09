//! Level 1 channel facade. Backend endpoints and errors stay private.

// region:    --- Modules

mod error;
mod mpsc;

pub use error::{EventBaseError, EventBaseResult};
pub use mpsc::{MpscRx, MpscTx, new_mpsc_bounded_default};

// #[cfg(test)]
// pub use DEFAULT_CAPACITY;

// endregion: --- Modules

pub const DEFAULT_CAPACITY: usize = 1000;
