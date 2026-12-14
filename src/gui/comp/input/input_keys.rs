use gpui::{App, KeyBinding, actions};

pub(super) const INPUT_KEY_CONTEXT: &str = "Input";

actions!(
	blueprint_input,
	[
		Backspace,
		Delete,
		Left,
		Right,
		SelectLeft,
		SelectRight,
		SelectAll,
		Home,
		End,
		Copy,
		Cut,
		Paste,
		Submit,
		ShowCharacterPalette,
	]
);

pub fn bind_input_keys(app: &mut App) {
	let context = Some(INPUT_KEY_CONTEXT);

	app.bind_keys([
		// -- Editing
		KeyBinding::new("backspace", Backspace, context),
		KeyBinding::new("delete", Delete, context),
		KeyBinding::new("enter", Submit, context),
		// -- Movement
		KeyBinding::new("left", Left, context),
		KeyBinding::new("right", Right, context),
		KeyBinding::new("home", Home, context),
		KeyBinding::new("end", End, context),
		KeyBinding::new("cmd-left", Home, context),
		KeyBinding::new("cmd-right", End, context),
		// -- Selection
		KeyBinding::new("shift-left", SelectLeft, context),
		KeyBinding::new("shift-right", SelectRight, context),
		KeyBinding::new("cmd-a", SelectAll, context),
		// -- Clipboard
		KeyBinding::new("cmd-c", Copy, context),
		KeyBinding::new("cmd-x", Cut, context),
		KeyBinding::new("cmd-v", Paste, context),
		// -- Platform
		KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, context),
	]);
}
