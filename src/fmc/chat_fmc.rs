use crate::model::{Chat, ChatBmc, Id, ModelManager, Result};
use gpui::{App, AppContext, EventEmitter, Task};

pub struct ChatFmc {
	mm: ModelManager,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatEvent {
	Created(Id),
	Updated(Id),
	Resync,
}

/// Constructor
impl ChatFmc {
	pub fn new(mm: ModelManager) -> Self {
		Self { mm }
	}
}

/// Queries
impl ChatFmc {
	pub fn list(&self, limit: Option<u32>, app: &App) -> Task<Result<Vec<Chat>>> {
		let mm = self.mm.clone();
		app.background_spawn(async move { ChatBmc::list(&mm, limit).await })
	}
}

/// Committed chat changes
impl EventEmitter<ChatEvent> for ChatFmc {}
