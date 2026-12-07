use super::Colors;
use gpui::Hsla;

/// Chat sidebar
impl Colors {
	pub fn bkg_chat_sidebar() -> Hsla {
		Self::bkg_navigation()
	}

	pub fn txt_chat_row() -> Hsla {
		Self::txt_muted()
	}

	pub fn bkg_chat_selected_row() -> Hsla {
		Self::bkg_selected()
	}

	pub fn txt_chat_selected_row() -> Hsla {
		Self::txt_selected()
	}
}
