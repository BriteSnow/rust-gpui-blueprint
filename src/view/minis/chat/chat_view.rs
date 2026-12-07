use super::chat_mini_state::ChatMiniState;
use crate::theme::ColorsExt as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
	Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled,
	Window, div, px, relative,
};

pub struct ChatView {
	// -- States
	state: Entity<ChatMiniState>,
}

/// Constructor
impl ChatView {
	pub(super) fn new(state: Entity<ChatMiniState>) -> Self {
		Self { state }
	}
}

/// Rendering
impl Render for ChatView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let messages = self.state.read(cx).active_messages();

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
			.child(self.div_messages(messages, cx))
			.child(self.div_composer(cx))
	}
}

/// Sub Divs
impl ChatView {
	fn div_messages(&self, messages: &[&'static str], cx: &Context<Self>) -> impl IntoElement {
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
			.children(
				messages
					.iter()
					.enumerate()
					.map(|(index, message)| self.div_message(message, index % 2 == 0, cx)),
			)
	}

	fn div_message(&self, message: &'static str, outgoing: bool, cx: &Context<Self>) -> impl IntoElement {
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
			.child(message)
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
