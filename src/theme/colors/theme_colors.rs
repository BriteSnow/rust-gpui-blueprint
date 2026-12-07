use super::{BaseColors, ChatColors, ColorScheme, SideBarColors};
use crate::global::UiPrefsState;
use gpui::{App, Global};
use gpui_component::Theme;

pub struct ThemeColors {
	pub base: BaseColors,
	pub chat: ChatColors,
	pub side_bar: SideBarColors,
}

/// Read the active semantic colors from an `App` or a `Context<T>`.
pub trait ColorsExt {
	fn colors(&self) -> &ThemeColors;
}

impl ColorsExt for App {
	fn colors(&self) -> &ThemeColors {
		self.global::<ThemeColors>()
	}
}

/// Constructor
impl ThemeColors {
	pub fn from_scheme(scheme: &ColorScheme) -> Self {
		let base = BaseColors::from_scheme(scheme);
		let chat = ChatColors::from_scheme(scheme);
		let side_bar = SideBarColors::from_scheme(scheme);

		Self { base, chat, side_bar }
	}
}

/// Lifecycle
impl ThemeColors {
	/// Installs the default scheme after component and UI preferences initialization.
	pub fn init(app: &mut App) {
		let scheme = ColorScheme::for_mode(UiPrefsState::color_mode(app));
		Self::set_scheme(app, &scheme);
	}

	pub fn set_scheme(app: &mut App, scheme: &ColorScheme) {
		Theme::change(scheme.mode, None, app);
		app.set_global(Self::from_scheme(scheme));
		Self::sync_component_theme(app, scheme);
		UiPrefsState::apply(app);
	}
}

impl Global for ThemeColors {}

// region:    --- Support

/// Component theme overrides
impl ThemeColors {
	fn sync_component_theme(app: &mut App, scheme: &ColorScheme) {
		Theme::global_mut(app).ring = scheme.dl(scheme.prime.s500(), scheme.prime.s600());
	}
}

// endregion: --- Support

// region:    --- Tests

#[cfg(test)]
#[path = "theme_colors_tests.rs"]
mod tests;

// endregion: --- Tests
