use crate::global::ThemeState;
use crate::support::color::oklch;
use gpui::{App, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

const BORDER_WIDTH: f32 = 2.;
const INNER_RADIUS: f32 = 12.;

pub struct RootView;

impl Render for RootView {
	fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let app: &App = cx;
		win.set_rem_size(app.global::<ThemeState>().rem_size());

		div()
			// -- Layout
			.size_full()
			.p(px(BORDER_WIDTH))
			// -- Style
			.bg(oklch(0.13, 0., 0.))
			.text_color(oklch(0.95, 0.015, 200.))
			.rounded(px(INNER_RADIUS + BORDER_WIDTH))
			.text_xl()
			// -- Content
			.child(
				div()
					// -- Layout
					.size_full()
					.flex()
					.items_center()
					.justify_center()
					// -- Style
					.bg(oklch(0.22, 0.025, 255.))
					.rounded(px(INNER_RADIUS))
					// -- Content
					.child("Hello, world!"),
			)
	}
}
