use crate::support::color::oklch;
use gpui::{Context, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div};

pub struct ChatMiniView;

/// Rendering
impl Render for ChatMiniView {
	fn render(&mut self, _win: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.size_full()
			.flex()
			.items_center()
			.justify_center()
			// -- Style
			.text_color(oklch(0.61, 0., 0.))
			.font_weight(FontWeight::BOLD)
			// -- Content
			.child("ChatMiniView")
	}
}
