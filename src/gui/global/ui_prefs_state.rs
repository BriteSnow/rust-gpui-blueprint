use crate::theme::{ColorScheme, ThemeColors, ThemeMode, apply_component_rem_size};
use gpui::{App, BorrowAppContext as _, Global, Pixels, px};
// use gpui_component::{Theme, ThemeMode};

const DEFAULT_REM_SIZE: Pixels = px(20.);
const REM_SIZE_STEP: Pixels = px(4.);
const MIN_REM_SIZE: Pixels = px(4.);

pub struct UiPrefsState {
	rem_size: Pixels,
	color_mode: ThemeMode,
}

/// Lifecycle
impl UiPrefsState {
	/// Installs the preferences and syncs the theme after
	/// component initialization and any initial theme selection.
	pub fn init(app: &mut App) {
		app.set_global(Self::default());
		Self::apply(app);
	}
}

/// Accessors
impl UiPrefsState {
	pub fn rem_size(app: &App) -> Pixels {
		app.global::<Self>().rem_size
	}

	pub fn color_mode(app: &App) -> ThemeMode {
		app.global::<Self>().color_mode
	}
}

/// Zoom adjustments
impl UiPrefsState {
	pub fn zoom_in(app: &mut App) {
		Self::update(app, Self::increase_rem_size);
	}

	pub fn zoom_out(app: &mut App) {
		Self::update(app, Self::decrease_rem_size);
	}

	pub fn reset_zoom(app: &mut App) {
		Self::update(app, Self::restore_rem_size);
	}
}

/// Color mode adjustments
impl UiPrefsState {
	pub fn set_color_mode(app: &mut App, mode: ThemeMode) {
		app.global_mut::<Self>().color_mode = mode;
		ThemeColors::set_scheme(app, &ColorScheme::for_mode(mode));
	}

	pub fn toggle_color_mode(app: &mut App) {
		let mode = match Self::color_mode(app) {
			ThemeMode::Dark => ThemeMode::Light,
			ThemeMode::Light => ThemeMode::Dark,
		};
		Self::set_color_mode(app, mode);
	}
}

impl Default for UiPrefsState {
	fn default() -> Self {
		Self {
			rem_size: DEFAULT_REM_SIZE,
			color_mode: ThemeMode::Dark,
		}
	}
}

impl Global for UiPrefsState {}

// region:    --- Support

/// State updates and theme synchronization
impl UiPrefsState {
	fn increase_rem_size(&mut self) {
		self.rem_size += REM_SIZE_STEP;
	}

	fn decrease_rem_size(&mut self) {
		self.rem_size = (self.rem_size - REM_SIZE_STEP).max(MIN_REM_SIZE);
	}

	fn restore_rem_size(&mut self) {
		self.rem_size = DEFAULT_REM_SIZE;
	}

	/// Reapplies the rem size used by the component root, including after a theme change.
	pub(crate) fn apply(app: &mut App) {
		// if using gpui-component
		// let rem_size = Self::rem_size(app);
		// Theme::global_mut(app).font_size = rem_size;

		let rem_size = Self::rem_size(app);
		apply_component_rem_size(app, rem_size);
		app.refresh_windows();
	}

	fn update(app: &mut App, f: impl FnOnce(&mut Self)) {
		app.update_global::<Self, _>(|prefs, _| f(prefs));
		Self::apply(app);
	}
}

// endregion: --- Support

// region:    --- Tests

#[cfg(test)]
mod tests {
	use super::{DEFAULT_REM_SIZE, MIN_REM_SIZE, REM_SIZE_STEP, UiPrefsState};

	#[test]
	fn zoom_changes_rem_size_by_one_step() {
		let mut prefs = UiPrefsState::default();

		prefs.increase_rem_size();
		assert_eq!(prefs.rem_size, DEFAULT_REM_SIZE + REM_SIZE_STEP);

		prefs.decrease_rem_size();
		assert_eq!(prefs.rem_size, DEFAULT_REM_SIZE);
	}

	#[test]
	fn zoom_out_stops_at_the_minimum_and_reset_restores_the_default() {
		let mut prefs = UiPrefsState::default();

		for _ in 0..8 {
			prefs.decrease_rem_size();
		}
		assert_eq!(prefs.rem_size, MIN_REM_SIZE);

		prefs.restore_rem_size();
		assert_eq!(prefs.rem_size, DEFAULT_REM_SIZE);
	}
}

// endregion: --- Tests
