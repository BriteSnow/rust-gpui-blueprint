//! Custom SVG icons embedded in the app binary.

/// Custom app icons. Add the SVG to `src/assets/icons/`, then add its path constant and `ICONS` entry here.
pub struct AppIconRegistry;

/// Asset paths
impl AppIconRegistry {
	pub const CHEVRON_DOWN: &'static str = "icons/chevron-down.svg";
	pub const HOME: &'static str = "icons/home.svg";
	pub const CHAT: &'static str = "icons/chat.svg";
	pub const THEME_DARK: &'static str = "icons/theme-dark.svg";
	pub const THEME_LIGHT: &'static str = "icons/theme-light.svg";
}

/// Lookup
impl AppIconRegistry {
	pub fn load(path: &str) -> Option<&'static [u8]> {
		ICONS.iter().find(|(icon_path, _)| *icon_path == path).map(|(_, bytes)| *bytes)
	}

	pub fn paths() -> impl Iterator<Item = &'static str> {
		ICONS.iter().map(|(path, _)| *path)
	}
}

// region:    --- Support

/// Embedded icons as `(asset path, svg bytes)`.
const ICONS: &[(&str, &[u8])] = &[
	//
	(AppIconRegistry::CHEVRON_DOWN, include_bytes!("icons/chevron-down.svg")),
	(AppIconRegistry::HOME, include_bytes!("icons/home.svg")),
	(AppIconRegistry::CHAT, include_bytes!("icons/chat.svg")),
	(AppIconRegistry::THEME_DARK, include_bytes!("icons/theme-dark.svg")),
	(AppIconRegistry::THEME_LIGHT, include_bytes!("icons/theme-light.svg")),
];

// endregion: --- Support
