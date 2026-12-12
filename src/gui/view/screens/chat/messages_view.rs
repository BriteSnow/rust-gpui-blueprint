//! Displays the shared message snapshot and keeps scrolling local to the list.

use super::content_state::ChatContentState;
use gpui::{Context, Entity, IntoElement, Render, ScrollHandle, Window};

/// Read-only list view; reading state during render is enough to receive redraws.
pub(super) struct ChatMessagesView {
	// -- States
	pub(super) state: Entity<ChatContentState>,
	pub(super) scroll: ScrollHandle,
	rendered_message_count: usize,
}

/// Constructor
impl ChatMessagesView {
	/// Creates a list backed by the content state's live snapshot.
	pub(super) fn new(state: Entity<ChatContentState>) -> Self {
		Self {
			state,
			scroll: ScrollHandle::new(),
			rendered_message_count: 0,
		}
	}
}

/// Rendering
impl Render for ChatMessagesView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let state = self.state.read(cx);
		let message_count = state.active_messages().len();
		if message_count > self.rendered_message_count {
			self.scroll.scroll_to_bottom();
		}
		self.rendered_message_count = message_count;
		self.div_messages(state, cx)
	}
}
