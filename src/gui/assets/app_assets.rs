use super::app_icon_registry::AppIconRegistry;
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub struct AppAssets;

/// Serves SVGs embedded in the application binary.
impl AssetSource for AppAssets {
	fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
		Ok(AppIconRegistry::load(path).map(Cow::Borrowed))
	}

	fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
		let paths = AppIconRegistry::paths()
			.filter(|icon_path| icon_path.starts_with(path))
			.map(SharedString::from)
			.collect();
		Ok(paths)
	}
}

// region:    --- Tests

#[cfg(test)]
mod tests {
	type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

	use super::*;

	#[test]
	fn test_assets_load_app_icons_ok() -> Result<()> {
		// -- Setup & Fixtures
		let paths = [
			"icons/chevron-down.svg",
			"icons/home.svg",
			"icons/chat.svg",
			"icons/theme-dark.svg",
			"icons/theme-light.svg",
		];

		// -- Exec & Check
		for path in paths {
			let bytes = AppAssets.load(path)?.ok_or("icon should load")?;
			assert!(!bytes.is_empty(), "icon '{path}' should not be empty");
		}
		assert!(AppAssets.load("icons/house.svg")?.is_none());

		Ok(())
	}
}

// endregion: --- Tests
