use super::app_icon_registry::AppIconRegistry;
use gpui::{Svg, svg};

/// Served by `gpui-kit-assets` through `AppAssets`.
/// That was the former Home icon source. Both icons are now embedded in the app.
///
/// App icon constructors. Each returns an SVG element the caller can size, tint, and transform.
pub struct AppIcon;

/// Named SVG constructors.
impl AppIcon {
	pub fn chevron_down() -> Svg {
		svg().path(AppIconRegistry::CHEVRON_DOWN)
	}

	pub fn home() -> Svg {
		svg().path(AppIconRegistry::HOME)
	}

	pub fn chat() -> Svg {
		svg().path(AppIconRegistry::CHAT)
	}

	pub fn theme_dark() -> Svg {
		svg().path(AppIconRegistry::THEME_DARK)
	}

	pub fn theme_light() -> Svg {
		svg().path(AppIconRegistry::THEME_LIGHT)
	}
}
