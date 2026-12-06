use super::chat_mini_state::{ChatId, ChatMiniState, ChatRecord};
use crate::support::color::oklch;
use gpui::{
	Context, Entity, EventEmitter, InteractiveElement, IntoElement, ParentElement, Render,
	StatefulInteractiveElement, Styled, Window, div, px, relative,
};

pub struct ChatListView {
	// -- States
	state: Entity<ChatMiniState>,
}

pub(super) struct ChatSelected(pub(super) ChatId);

/// Constructor
impl ChatListView {
	pub(super) fn new(state: Entity<ChatMiniState>) -> Self {
		Self { state }
	}
}

/// Selection events
impl EventEmitter<ChatSelected> for ChatListView {}

/// Rendering
impl Render for ChatListView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let state = self.state.read(cx);
		let active_chat_id = state.active_chat_id();

		div()
			// -- Layout
			.w(relative(0.30))
			.min_w(px(156.))
			.max_w(px(250.))
			.flex_none()
			.flex()
			.flex_col()
			.gap(px(8.))
			.px(px(16.))
			.pt(px(56.))
			// -- Style
			.bg(oklch(0.22, 0.012, 250.))
			// -- Content
			.children(
				state
					.chats()
					.iter()
					.map(|chat| self.div_chat_row(chat, chat.id == active_chat_id, cx)),
			)
	}
}

/// Sub Divs
impl ChatListView {
	fn div_chat_row(&self, chat: &ChatRecord, active: bool, cx: &Context<Self>) -> impl IntoElement {
		let id = chat.id;
		let (background, text) = if active {
			(oklch(0.37, 0.047, 160.), oklch(0.92, 0.026, 158.))
		} else {
			(oklch(0.22, 0.012, 250.), oklch(0.72, 0.021, 250.))
		};

		div()
			// -- Identity
			.id(id)
			// -- Layout
			.px(px(10.))
			.py(px(7.))
			// -- Style
			.bg(background)
			.rounded(px(7.))
			.text_color(text)
			.truncate()
			.cursor_pointer()
			// -- Content
			.child(chat.title)
			// -- Behavior
			.on_click(cx.listener(move |_, _, _, cx| cx.emit(ChatSelected(id))))
	}
}
