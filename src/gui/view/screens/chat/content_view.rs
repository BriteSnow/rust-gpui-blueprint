use super::screen_state::{ChatScreenState, PaneStatus};
use crate::model::{Author, Message};
use crate::theme::ColorsExt as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
	Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled,
	Window, div, px, relative,
};

pub struct ChatContentView {
	// -- States
	state: Entity<ChatScreenState>,
}

/// Constructor
impl ChatContentView {
	pub(super) fn new(state: Entity<ChatScreenState>) -> Self {
		Self { state }
	}
}

/// Rendering
impl Render for ChatContentView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let state = self.state.read(cx);

		div()
			// -- Layout
			.min_w_0()
			.min_h_0()
			.flex_1()
			.flex()
			.flex_col()
			.px(px(18.))
			.pt(px(36.))
			.pb(px(18.))
			.gap(px(12.))
			// -- Style
			.bg(cx.colors().chat.bkg)
			// -- Content
			.child(self.div_messages(state, cx))
			.child(self.div_composer(cx))
	}
}

/// Sub Divs
impl ChatContentView {
	fn div_messages(&self, state: &ChatScreenState, cx: &Context<Self>) -> impl IntoElement {
		div()
			// -- Identity
			.id("chat-messages")
			// -- Layout
			.min_h_0()
			.flex_1()
			.flex()
			.flex_col()
			.gap(px(18.))
			.pt(px(24.))
			// -- Style
			.overflow_y_scroll()
			// -- Content
			.children(self.div_status(state, cx))
			.children(state.active_messages().iter().map(|message| self.div_message(message, cx)))
	}

	fn div_status(&self, state: &ChatScreenState, cx: &Context<Self>) -> Option<impl IntoElement> {
		let (label, can_retry) = match state.messages_status() {
			PaneStatus::Loading => ("Loading messages...".into(), false),
			PaneStatus::Ready if state.active_chat_id().is_none() => ("No chat selected.".into(), false),
			PaneStatus::Ready if state.active_messages().is_empty() => ("No messages yet.".into(), false),
			PaneStatus::Ready => return None,
			PaneStatus::Failed(error) => (format!("Could not load messages: {error}"), true),
		};

		Some(
			div()
				// -- Layout
				.flex_none()
				.flex()
				.flex_col()
				.gap(px(4.))
				// -- Content
				.child(label)
				.when(can_retry, |el| {
					el.child(
						div()
							// -- Identity
							.id("retry-messages")
							// -- Style
							.cursor_pointer()
							// -- Content
							.child("Retry")
							// -- Behavior
							.on_click(cx.listener(|this, _, _, cx| {
								this.state.update(cx, |state, cx| state.reload_messages(cx));
							})),
					)
				}),
		)
	}

	fn div_message(&self, message: &Message, cx: &Context<Self>) -> impl IntoElement {
		let outgoing = message.author == Author::User;
		let colors = &cx.colors().chat;
		let (background, text) = if outgoing {
			(colors.bkg_outgoing, colors.txt_outgoing)
		} else {
			(colors.bkg_incoming, colors.txt_incoming)
		};

		div()
			// -- Layout
			.flex_none()
			.max_w(relative(0.87))
			.when(outgoing, |el| el.self_end())
			.when(!outgoing, |el| el.self_start())
			.px(px(16.))
			.py(px(12.))
			// -- Style
			.bg(background)
			.rounded(px(14.))
			.text_color(text)
			// -- Content
			.child(message.content.clone())
	}

	fn div_composer(&self, cx: &Context<Self>) -> impl IntoElement {
		let colors = &cx.colors().chat;

		div()
			// -- Layout
			.flex_none()
			.h(px(48.))
			.flex()
			.items_center()
			.justify_between()
			.gap(px(8.))
			.px(px(12.))
			// -- Style
			.bg(colors.bkg_composer)
			.border_1()
			.border_color(colors.bdr_composer)
			.rounded(px(12.))
			.text_color(colors.txt_composer_placeholder)
			// -- Content
			.child(
				div()
					// -- Layout
					.min_w_0()
					// -- Style
					.truncate()
					// -- Content
					.child("Write a message"),
			)
			.child(
				div()
					// -- Layout
					.size(px(26.))
					.flex_none()
					// -- Style
					.rounded_full()
					.bg(colors.bkg_send),
			)
	}
}
