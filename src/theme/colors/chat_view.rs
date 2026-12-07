use super::Colors;
use gpui::Hsla;

/// Chat conversation and composer
impl Colors {
	pub fn txt_chat() -> Hsla {
		Self::txt_content()
	}

	pub fn bkg_chat() -> Hsla {
		Self::bkg_content()
	}

	pub fn bkg_chat_outgoing() -> Hsla {
		Self::bkg_surface_emphasized()
	}

	pub fn txt_chat_outgoing() -> Hsla {
		Self::txt_emphasis()
	}

	pub fn bkg_chat_incoming() -> Hsla {
		Self::bkg_surface_raised()
	}

	pub fn txt_chat_incoming() -> Hsla {
		Self::txt_secondary()
	}

	pub fn bkg_chat_composer() -> Hsla {
		Self::bkg_input()
	}

	pub fn bdr_chat_composer() -> Hsla {
		Self::bdr_input()
	}

	pub fn txt_chat_composer_placeholder() -> Hsla {
		Self::txt_placeholder()
	}

	pub fn bkg_chat_send() -> Hsla {
		Self::bkg_accent()
	}
}
