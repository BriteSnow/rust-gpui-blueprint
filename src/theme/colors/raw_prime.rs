#![allow(unused)] // not all used, but needed for consistency

use super::Colors;
use crate::support::color::oklch;
use gpui::Hsla;

/// Prime accent swatches
impl Colors {
	pub fn prime_050() -> Hsla {
		oklch(0.984, 0.008, 158.)
	}

	pub fn prime_100() -> Hsla {
		oklch(0.968, 0.016, 158.)
	}

	pub fn prime_200() -> Hsla {
		oklch(0.929, 0.032, 158.)
	}

	pub fn prime_300() -> Hsla {
		oklch(0.869, 0.067, 155.)
	}

	pub fn prime_350() -> Hsla {
		oklch(0.80, 0.15, 148.)
	}

	pub fn prime_400() -> Hsla {
		oklch(0.704, 0.145, 158.)
	}

	pub fn prime_500() -> Hsla {
		oklch(0.554, 0.120, 158.)
	}

	pub fn prime_600() -> Hsla {
		oklch(0.446, 0.090, 160.)
	}

	pub fn prime_700() -> Hsla {
		oklch(0.372, 0.047, 160.)
	}

	pub fn prime_800() -> Hsla {
		oklch(0.279, 0.033, 160.)
	}

	pub fn prime_850() -> Hsla {
		oklch(0.245, 0.027, 160.)
	}

	pub fn prime_900() -> Hsla {
		oklch(0.208, 0.022, 160.)
	}

	pub fn prime_950() -> Hsla {
		oklch(0.129, 0.009, 160.)
	}
}
