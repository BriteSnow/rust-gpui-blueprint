#![allow(unused)] // not all used, but needed for consistency

use super::Colors;
use crate::support::color::oklch;
use gpui::Hsla;

/// Slate surface and foreground swatches
impl Colors {
	pub fn slate_050() -> Hsla {
		oklch(0.984, 0.003, 248.)
	}

	pub fn slate_100() -> Hsla {
		oklch(0.968, 0.007, 248.)
	}

	pub fn slate_200() -> Hsla {
		oklch(0.929, 0.013, 255.)
	}

	pub fn slate_300() -> Hsla {
		oklch(0.869, 0.022, 253.)
	}

	pub fn slate_350() -> Hsla {
		oklch(0.81, 0.022, 250.)
	}

	pub fn slate_400() -> Hsla {
		oklch(0.704, 0.040, 257.)
	}

	pub fn slate_450() -> Hsla {
		oklch(0.65, 0.020, 250.)
	}

	pub fn slate_500() -> Hsla {
		oklch(0.554, 0.046, 257.)
	}

	pub fn slate_600() -> Hsla {
		oklch(0.446, 0.043, 257.)
	}

	pub fn slate_700() -> Hsla {
		oklch(0.372, 0.044, 257.)
	}

	pub fn slate_750() -> Hsla {
		oklch(0.31, 0.015, 252.)
	}

	pub fn slate_800() -> Hsla {
		oklch(0.279, 0.041, 260.)
	}

	pub fn slate_850() -> Hsla {
		oklch(0.245, 0.042, 262.)
	}

	pub fn slate_900() -> Hsla {
		oklch(0.208, 0.042, 266.)
	}

	pub fn slate_950() -> Hsla {
		oklch(0.129, 0.042, 265.)
	}
}
