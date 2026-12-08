use super::chat_list_view::ChatListView;
use super::chat_mini_state::ChatMiniState;
use super::chat_view::ChatView;
use crate::fmc::FmcRegistry;
use crate::model::Id;
use crate::theme::ColorsExt as _;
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
	pub fn new(fmcs: FmcRegistry, cx: &mut Context<Self>) -> Self {
		// -- States
		let state = cx.new(|cx| ChatMiniState::new(fmcs.chats, fmcs.messages, cx));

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
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.size_full()
			.flex()
			// -- Style
			.overflow_hidden()
			.rounded(px(12.))
			.text_color(cx.colors().chat.txt)
			.text_sm()
			// -- Content
			.child(self.chat_list.clone())
			.child(self.chat.clone())
	}
}

/// Selection
impl ChatMiniView {
	fn select_chat(&mut self, id: Id, cx: &mut Context<Self>) {
		self.state.update(cx, |state, cx| {
			state.select_chat(id, cx);
		});
	}
}
