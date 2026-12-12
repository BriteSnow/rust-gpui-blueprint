use super::InputState;
use super::input_keys::INPUT_KEY_CONTEXT;
use super::input_text::InputText;
use crate::theme::ColorsExt as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
	App, Context, CursorStyle, Entity, Focusable as _, InteractiveElement as _, IntoElement, MouseButton,
	ParentElement as _, RenderOnce, Styled as _, Window, div,
};

const SELECTION_OPACITY: f32 = 0.35;

/// Single-line text input rendered from a shared `Entity<InputState>`.
#[derive(IntoElement)]
pub struct Input {
	state: Entity<InputState>,
	borderless: bool,
}

/// Constructor
impl Input {
	pub fn new(state: &Entity<InputState>) -> Self {
		Self {
			state: state.clone(),
			borderless: false,
		}
	}

	/// Leaves the border and its focus styling to the enclosing container.
	pub fn borderless(mut self) -> Self {
		self.borderless = true;
		self
	}
}

/// Rendering
impl RenderOnce for Input {
	fn render(self, win: &mut Window, cx: &mut App) -> impl IntoElement {
		let focus_handle = self.state.read(cx).focus_handle(cx);
		let colors = &cx.colors().base;
		let border_color = if focus_handle.is_focused(win) {
			colors.bkg_accent
		} else {
			colors.bdr_input
		};
		let (background, text_color) = (colors.bkg_input, colors.txt_content);
		let text = InputText::new(
			&self.state,
			colors.txt_placeholder,
			colors.txt_content,
			colors.bkg_accent.opacity(SELECTION_OPACITY),
		);
		let state = &self.state;

		div()
			// -- Layout
			.w_full()
			.flex()
			.items_center()
			.px_2()
			.py_1()
			// -- Style
			.bg(background)
			.when(!self.borderless, |el| el.border_1().border_color(border_color))
			.rounded_md()
			.text_color(text_color)
			.cursor(CursorStyle::IBeam)
			// -- Content
			.child(
				div()
					// -- Layout
					.flex_1()
					.min_w_0()
					.overflow_hidden()
					// -- Content
					.child(text),
			)
			// -- Behavior
			.key_context(INPUT_KEY_CONTEXT)
			.track_focus(&focus_handle)
			.on_action(listen(state, InputState::backspace))
			.on_action(listen(state, InputState::delete))
			.on_action(listen(state, InputState::left))
			.on_action(listen(state, InputState::right))
			.on_action(listen(state, InputState::select_left))
			.on_action(listen(state, InputState::select_right))
			.on_action(listen(state, InputState::select_all))
			.on_action(listen(state, InputState::home))
			.on_action(listen(state, InputState::end))
			.on_action(listen(state, InputState::copy))
			.on_action(listen(state, InputState::cut))
			.on_action(listen(state, InputState::paste))
			.on_action(listen(state, InputState::submit))
			.on_action(listen(state, InputState::show_character_palette))
			.on_mouse_down(MouseButton::Left, listen(state, InputState::on_mouse_down))
			.on_mouse_up(MouseButton::Left, listen(state, InputState::on_mouse_up))
			.on_mouse_up_out(MouseButton::Left, listen(state, InputState::on_mouse_up))
			.on_mouse_move(listen(state, InputState::on_mouse_move))
			// click outside → drop focus
			.on_mouse_down_out(listen(state, InputState::on_mouse_down_out))
	}
}

// region:    --- Support

/// Adapts an `InputState` method into an element listener.
fn listen<E: 'static>(
	state: &Entity<InputState>,
	handler: impl Fn(&mut InputState, &E, &mut Window, &mut Context<InputState>) + 'static,
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
	let state = state.clone();
	move |event: &E, win: &mut Window, app: &mut App| {
		state.update(app, |state, cx| handler(state, event, win, cx));
	}
}

// endregion: --- Support
