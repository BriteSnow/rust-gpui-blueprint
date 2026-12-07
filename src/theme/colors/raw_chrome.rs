#![allow(unused)] // not all used, but needed for consistency

use super::Colors;
use crate::support::color::oklch;
use gpui::Hsla;

/// Raw OKLCH swatches, suffixed by lightness on a 0 to 100 scale.
///
/// The current suffixes are ordinal steps, from 050 (lightest) to 950 (darkest).
impl Colors {
	pub fn chrome_050() -> Hsla {
		oklch(0.984, 0., 0.)
	}

	pub fn chrome_100() -> Hsla {
		oklch(0.968, 0.015, 200.)
	}

	pub fn chrome_200() -> Hsla {
		oklch(0.929, 0.016, 200.)
	}

	pub fn chrome_300() -> Hsla {
		oklch(0.869, 0.020, 200.)
	}

	pub fn chrome_400() -> Hsla {
		oklch(0.704, 0.027, 255.)
	}

	pub fn chrome_500() -> Hsla {
		oklch(0.554, 0.029, 255.)
	}

	pub fn chrome_600() -> Hsla {
		oklch(0.446, 0.026, 255.)
	}

	pub fn chrome_700() -> Hsla {
		oklch(0.372, 0.023, 255.)
	}

	pub fn chrome_800() -> Hsla {
		oklch(0.279, 0.022, 255.)
	}

	pub fn chrome_850() -> Hsla {
		oklch(0.245, 0.021, 255.)
	}

	pub fn chrome_900() -> Hsla {
		oklch(0.208, 0.025, 255.)
	}

	pub fn chrome_950() -> Hsla {
		oklch(0.129, 0., 0.)
	}
}
