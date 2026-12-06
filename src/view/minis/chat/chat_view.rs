use super::chat_mini_state::ChatMiniState;
use crate::support::color::oklch;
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
			.bg(oklch(0.25, 0.014, 250.))
			// -- Content
			.child(self.div_messages(messages))
			.child(self.div_composer())
	}
}

/// Sub Divs
impl ChatView {
	fn div_messages(&self, messages: &[&'static str]) -> impl IntoElement {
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
					.map(|(index, message)| self.div_message(message, index % 2 == 0)),
			)
	}

	fn div_message(&self, message: &'static str, outgoing: bool) -> impl IntoElement {
		let (background, text) = if outgoing {
			(oklch(0.39, 0.028, 251.), oklch(0.92, 0.014, 250.))
		} else {
			(oklch(0.31, 0.015, 252.), oklch(0.81, 0.022, 250.))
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

	fn div_composer(&self) -> impl IntoElement {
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
			.bg(oklch(0.20, 0.012, 250.))
			.border_1()
			.border_color(oklch(0.38, 0.018, 250.))
			.rounded(px(12.))
			.text_color(oklch(0.65, 0.020, 250.))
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
					.bg(oklch(0.80, 0.15, 148.)),
			)
	}
}
