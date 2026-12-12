use super::screen_state::{ChatScreenState, PaneStatus};
use crate::model::{Chat, Id};
use crate::theme::ColorsExt as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
	Context, Entity, EventEmitter, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
	Styled, Window, div, px, relative,
};

pub struct ChatSideView {
	// -- States
	state: Entity<ChatScreenState>,
}

pub(super) struct ChatSelected(pub(super) Id);

/// Constructor
impl ChatSideView {
	pub(super) fn new(state: Entity<ChatScreenState>) -> Self {
		Self { state }
	}
}

/// Selection events
impl EventEmitter<ChatSelected> for ChatSideView {}

/// Rendering
impl Render for ChatSideView {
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
			.children(self.div_status(state, cx))
			.children(
				state
					.chats()
					.iter()
					.map(|chat| self.div_chat_row(chat, Some(chat.id) == active_chat_id, cx)),
			)
	}
}

/// Sub Divs
impl ChatSideView {
	fn div_status(&self, state: &ChatScreenState, cx: &Context<Self>) -> Option<impl IntoElement> {
		let (label, can_retry) = match state.chats_status() {
			PaneStatus::Loading => ("Loading chats...".into(), false),
			PaneStatus::Ready if state.chats().is_empty() => ("No chats yet.".into(), false),
			PaneStatus::Ready => return None,
			PaneStatus::Failed(error) => (format!("Could not load chats: {error}"), true),
		};

		Some(
			div()
				// -- Layout
				.flex()
				.flex_col()
				.gap(px(4.))
				// -- Content
				.child(label)
				.when(can_retry, |el| {
					el.child(
						div()
							// -- Identity
							.id("retry-chats")
							// -- Style
							.cursor_pointer()
							// -- Content
							.child("Retry")
							// -- Behavior
							.on_click(cx.listener(|this, _, _, cx| {
								this.state.update(cx, |state, cx| state.reload_chats(cx));
							})),
					)
				}),
		)
	}

	fn div_chat_row(&self, chat: &Chat, active: bool, cx: &Context<Self>) -> impl IntoElement {
		let id = chat.id;
		let colors = &cx.colors().side_bar;
		let (background, text) = if active {
			(colors.bkg_selected_row, colors.txt_selected_row)
		} else {
			(colors.bkg, colors.txt_row)
		};

		div()
			// -- Identity
			.id(id.to_string())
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
			.child(chat.title.clone())
			// -- Behavior
			.on_click(cx.listener(move |_, _, _, cx| cx.emit(ChatSelected(id))))
	}
}
