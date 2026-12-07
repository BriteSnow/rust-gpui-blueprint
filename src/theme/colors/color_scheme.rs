use super::{Scale, scale_colors};
use gpui::Hsla;
use gpui_component::ThemeMode;
use std::sync::LazyLock;

pub struct ColorScheme {
	pub mode: ThemeMode,

	pub chrome: Scale,
	pub prime: Scale,
	pub slate: Scale,
}

/// Constructors
impl ColorScheme {
	pub fn default_dark() -> Self {
		Self::with_mode(ThemeMode::Dark)
	}

	pub fn default_light() -> Self {
		Self::with_mode(ThemeMode::Light)
	}

	pub fn for_mode(mode: ThemeMode) -> Self {
		match mode {
			ThemeMode::Dark => Self::default_dark(),
			ThemeMode::Light => Self::default_light(),
		}
	}
}

/// Mode-aware swatch selection
impl ColorScheme {
	pub fn dl(&self, dark: Hsla, light: Hsla) -> Hsla {
		match self.mode {
			ThemeMode::Dark => dark,
			ThemeMode::Light => light,
		}
	}
}

// region:    --- Support

/// Shared palette construction
impl ColorScheme {
	fn with_mode(mode: ThemeMode) -> Self {
		static SHARED_SCALES: LazyLock<(Scale, Scale)> =
			LazyLock::new(|| (scale_colors::chrome(), scale_colors::prime()));
		static DARK_SLATE: LazyLock<Scale> = LazyLock::new(|| scale_colors::slate(ThemeMode::Dark));
		static LIGHT_SLATE: LazyLock<Scale> = LazyLock::new(|| scale_colors::slate(ThemeMode::Light));

		let (chrome, prime) = *SHARED_SCALES;
		let slate = match mode {
			ThemeMode::Dark => *DARK_SLATE,
			ThemeMode::Light => *LIGHT_SLATE,
		};

		Self {
			mode,
			chrome,
			prime,
			slate,
		}
	}
}

// endregion: --- Support
