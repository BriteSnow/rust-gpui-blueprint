use super::chat_list_view::ChatListView;
use super::chat_view::ChatView;
use crate::support::color::oklch;
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px};

pub struct ChatMiniView {
	// -- Subviews
	chat_list: Entity<ChatListView>,
	chat: Entity<ChatView>,
}

/// Constructor
impl ChatMiniView {
	pub fn new(cx: &mut Context<Self>) -> Self {
		// -- Subviews
		let chat = ChatView::new(
			"design-review",
			vec![
				"How does the new layout look?".into(),
				"The sidebar and message pane feel balanced. Let's keep the composer at the bottom so it stays easy to find.".into(),
				"Agreed. Let's go with that.".into(),
			],
		);
		let chat_list = cx.new(|_| ChatListView::new(chat.chat_id()));
		let chat = cx.new(|_| chat);
		Self { chat_list, chat }
	}
}

/// Rendering
impl Render for ChatMiniView {
	fn render(&mut self, _win: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.size_full()
			.flex()
			// -- Style
			.overflow_hidden()
			.rounded(px(12.))
			.text_color(oklch(0.91, 0.015, 250.))
			.text_sm()
			// -- Content
			.child(self.chat_list.clone())
			.child(self.chat.clone())
	}
}
