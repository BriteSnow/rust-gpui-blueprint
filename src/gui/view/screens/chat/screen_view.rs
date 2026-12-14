//! Routes sidebar selection events to the conversation without sharing screen state.

use super::content_view::ChatContentView;
use super::side_view::{ChatSideEvent, ChatSideView};
use crate::fmc::FmcRegistry;
use crate::model::Id;
use crate::theme::ColorsExt as _;
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px};

/// Composes the sidebar and content and keeps their communication one-way.
pub struct ChatScreenView {
	// -- States

	// -- Subviews
	side: Entity<ChatSideView>,
	content: Entity<ChatContentView>,

	_subs: [Subscription; 1],
}

/// Constructor
impl ChatScreenView {
	/// Connects the owning views without exposing either one's data to the other.
	pub fn new(fmcs: FmcRegistry, win: &mut Window, cx: &mut Context<Self>) -> Self {
		// -- States
		let FmcRegistry { chats, messages } = fmcs;

		// -- Subviews
		let side = cx.new(|cx| ChatSideView::new(chats, cx));
		let content = cx.new(|cx| ChatContentView::new(messages, win, cx));
		let selection_subscription = cx.subscribe_in(&side, win, |this, _, event, win, cx| {
			let ChatSideEvent::Selected(id) = *event;
			this.select_chat(id, win, cx);
		});

		Self {
			side,
			content,
			_subs: [selection_subscription],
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
			.child(self.side.clone())
			.child(self.content.clone())
	}
}

/// Selection
impl ChatScreenView {
	fn select_chat(&mut self, id: Option<Id>, win: &mut Window, cx: &mut Context<Self>) {
		self.content.update(cx, |content, cx| content.set_chat(id, win, cx));
	}
}
