use super::content_view::ChatContentView;
use super::screen_state::ChatScreenState;
use super::side_view::ChatSideView;
use crate::fmc::FmcRegistry;
use crate::model::Id;
use crate::theme::ColorsExt as _;
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px};

pub struct ChatScreenView {
	// -- States
	state: Entity<ChatScreenState>,

	// -- Subviews
	chat_list: Entity<ChatSideView>,
	chat: Entity<ChatContentView>,

	_selection_subscription: Subscription,
}

/// Constructor
impl ChatScreenView {
	pub fn new(fmcs: FmcRegistry, cx: &mut Context<Self>) -> Self {
		// -- States
		let state = cx.new(|cx| ChatScreenState::new(fmcs.chats, fmcs.messages, cx));

		// -- Subviews
		let chat_list = cx.new(|_| ChatSideView::new(state.clone()));
		let chat = cx.new(|_| ChatContentView::new(state.clone()));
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
impl Render for ChatScreenView {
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
impl ChatScreenView {
	fn select_chat(&mut self, id: Id, cx: &mut Context<Self>) {
		self.state.update(cx, |state, cx| {
			state.select_chat(id, cx);
		});
	}
}
