use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

pub struct HelloMiniView;

/// Rendering
impl Render for HelloMiniView {
	fn render(&mut self, _win: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.size_full()
			.flex()
			.items_center()
			.justify_center()
			// -- Content
			.child("Hello, world!")
	}
}
