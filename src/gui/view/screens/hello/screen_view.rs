use crate::theme::ColorsExt as _;
use gpui::{
	AppContext as _, Context, Entity, Focusable as _, InteractiveElement as _, IntoElement, ParentElement, Render,
	SharedString, StatefulInteractiveElement as _, Styled, Window, div, px, rems,
};
use gpui_component::input::{Input, InputState};

const HOME_INSET_Y: f32 = 6.;
const DEFAULT_GREETING: &str = "Hello from MiniView";

pub struct HelloScreenView {
	// -- States
	name_input: Entity<InputState>,
}

/// Constructor
impl HelloScreenView {
	pub fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
		let name_input = cx.new(|cx| InputState::new(win, cx).placeholder("Type your name"));
		Self { name_input }
	}
}

/// Rendering
impl Render for HelloScreenView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		// -- Compute Text to Display
		let value = self.name_input.read(cx).value();
		let name = value.trim();
		let greeting: SharedString = if name.is_empty() {
			DEFAULT_GREETING.into()
		} else {
			format!("Hello {name}").into()
		};
		let colors = cx.colors();

		// -- Render
		div()
			// -- Identity
			.id("home-content")
			// -- Layout
			.size_full()
			.min_h(px(0.))
			.flex()
			.flex_col()
			.items_center()
			.px_4()
			.overflow_y_scroll()
			// -- Style
			.bg(colors.base.win_background)
			// .rounded_b(px(INNER_RADIUS))
			// -- Content
			.child(self.div_home_spacer())
			.child(self.div_input(cx))
			.child(self.div_text(greeting))
			.child(self.div_home_spacer())
	}
}

/// Sub Divs
impl HelloScreenView {
	fn div_input(&self, cx: &Context<Self>) -> impl IntoElement {
		let focus_handle = self.name_input.read(cx).focus_handle(cx);

		div()
			// -- Layout
			.flex_none()
			.w_full()
			.max_w(rems(14.))
			// -- Content
			.child(Input::new(&self.name_input))
			// -- Behavior
			.on_mouse_down_out(move |_, win, app| {
				if focus_handle.is_focused(win) {
					win.blur(app);
				}
			})
	}

	fn div_text(&self, greeting: SharedString) -> impl IntoElement {
		div()
			// -- Layout
			.flex_none()
			.w_full()
			.mt_3()
			// -- Style
			.text_center()
			// -- Content
			.child(greeting)
	}
}

/// Home layout
impl HelloScreenView {
	fn div_home_spacer(&self) -> impl IntoElement {
		div()
			// -- Layout
			.flex_1()
			.min_h(px(HOME_INSET_Y))
	}
}
