use super::chat_mini_state::{ChatId, ChatMiniState, ChatRecord};
use crate::theme::ColorsExt as _;
use gpui::{
	Context, Entity, EventEmitter, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
	Styled, Window, div, px, relative,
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
			.bg(cx.colors().side_bar.bkg)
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
		let colors = &cx.colors().side_bar;
		let (background, text) = if active {
			(colors.bkg_selected_row, colors.txt_selected_row)
		} else {
			(colors.bkg, colors.txt_row)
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
