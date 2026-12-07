#![allow(unused)] // not all used, but needed for consistency

use gpui::Hsla;

pub struct Colors;

/// Shared chrome and foregrounds
impl Colors {
	pub fn txt_primary() -> Hsla {
		Self::chrome_100()
	}

	pub fn win_border() -> Hsla {
		Self::chrome_950()
	}

	pub fn win_background() -> Hsla {
		Self::chrome_900()
	}

	pub fn bkg_switcher() -> Hsla {
		Self::chrome_950()
	}

	pub fn txt_switcher_inactive() -> Hsla {
		Self::chrome_400()
	}
}

/// Shared content and navigation surfaces
impl Colors {
	pub fn bkg_navigation() -> Hsla {
		Self::slate_900()
	}

	pub fn bkg_content() -> Hsla {
		Self::slate_850()
	}

	pub fn bkg_surface_raised() -> Hsla {
		Self::slate_750()
	}

	pub fn bkg_surface_emphasized() -> Hsla {
		Self::slate_700()
	}
}

/// Shared text hierarchy
impl Colors {
	pub fn txt_content() -> Hsla {
		Self::slate_200()
	}

	pub fn txt_emphasis() -> Hsla {
		Self::slate_200()
	}

	pub fn txt_secondary() -> Hsla {
		Self::slate_350()
	}

	pub fn txt_muted() -> Hsla {
		Self::slate_400()
	}
}

/// Shared input and interaction colors
impl Colors {
	pub fn bkg_input() -> Hsla {
		Self::slate_900()
	}

	pub fn bdr_input() -> Hsla {
		Self::slate_700()
	}

	pub fn txt_placeholder() -> Hsla {
		Self::slate_450()
	}

	pub fn bkg_hover() -> Hsla {
		Self::bkg_surface_raised()
	}

	pub fn bkg_selected() -> Hsla {
		Self::prime_700()
	}

	pub fn bkg_selected_hover() -> Hsla {
		Self::prime_600()
	}

	pub fn txt_selected() -> Hsla {
		Self::prime_200()
	}

	pub fn bkg_accent() -> Hsla {
		Self::prime_350()
	}
}

/// Icon colors by interaction state
impl Colors {
	pub fn ico_default() -> Hsla {
		Self::chrome_050()
	}

	pub fn ico_active() -> Hsla {
		Self::prime_200()
	}

	pub fn ico_disabled() -> Hsla {
		Self::chrome_500()
	}
}
