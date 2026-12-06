use super::chat_list_view::ChatListView;
use super::chat_mini_state::{ChatId, ChatMiniState};
use super::chat_view::ChatView;
use crate::support::color::oklch;
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px};

pub struct ChatMiniView {
	// -- States
	state: Entity<ChatMiniState>,

	// -- Subviews
	chat_list: Entity<ChatListView>,
	chat: Entity<ChatView>,

	_selection_subscription: Subscription,
}

/// Constructor
impl ChatMiniView {
	pub fn new(cx: &mut Context<Self>) -> Self {
		// -- States
		let state = cx.new(|_| ChatMiniState::default());

		// -- Subviews
		let chat_list = cx.new(|_| ChatListView::new(state.clone()));
		let chat = cx.new(|_| ChatView::new(state.clone()));
		let selection_subscription = cx.subscribe(&chat_list, |this, _, event, cx| {
			this.select_chat(event.0, cx);
		});

		Self {
			state,
			chat_list,
			chat,
			_selection_subscription: selection_subscription,
		}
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

/// Selection
impl ChatMiniView {
	fn select_chat(&mut self, id: ChatId, cx: &mut Context<Self>) {
		self.state.update(cx, |state, cx| {
			if state.select_chat(id) {
				cx.notify();
			}
		});
	}
}
