use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, black, div, white};

pub struct RootView;

impl Render for RootView {
	fn render(&mut self, _win: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.size_full()
			.flex()
			.items_center()
			.justify_center()
			// -- Style
			.bg(white())
			.text_color(black())
			.text_xl()
			// -- Content
			.child("Hello, world!")
	}
}
