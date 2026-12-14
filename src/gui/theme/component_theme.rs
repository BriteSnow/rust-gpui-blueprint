//! Maps the app palette and rem size onto the shared gpui-component theme.

use super::{ColorScheme, ThemeMode};
use gpui::{App, Pixels};
use gpui_component::{Theme as ComponentTheme, ThemeMode as ComponentThemeMode};

/// Selects the component mode before overriding tokens, since changing mode resets the palette.
pub(crate) fn apply_component_theme(app: &mut App, scheme: &ColorScheme) {
	let mode = match scheme.mode {
		ThemeMode::Dark => ComponentThemeMode::Dark,
		ThemeMode::Light => ComponentThemeMode::Light,
	};
	ComponentTheme::change(mode, None, app);

	let theme = ComponentTheme::global_mut(app);
	let chrome = &scheme.chrome;
	let prime = &scheme.prime;

	// -- Surfaces & text
	theme.background = scheme.dl(chrome.s850(), chrome.s050());
	theme.foreground = scheme.dl(chrome.s100(), chrome.s900());
	theme.muted_foreground = scheme.dl(chrome.s500(), chrome.s400());

	// -- Input
	theme.input = scheme.dl(chrome.s700(), chrome.s200());
	theme.ring = prime.s500();
	theme.caret = prime.s400();
	theme.selection = prime.s500().opacity(0.35);
}

pub(crate) fn apply_component_rem_size(app: &mut App, rem_size: Pixels) {
	ComponentTheme::global_mut(app).font_size = rem_size;
}
