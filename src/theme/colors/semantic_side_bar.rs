use super::ColorScheme;
use gpui::Hsla;

pub struct SideBarColors {
	pub bkg: Hsla,
	pub txt_row: Hsla,
	pub bkg_selected_row: Hsla,
	pub txt_selected_row: Hsla,
}

/// Chat sidebar
impl SideBarColors {
	pub fn from_scheme(s: &ColorScheme) -> Self {
		Self {
			bkg: s.dl(s.slate.s900(), s.slate.s150()),
			txt_row: s.dl(s.slate.s400(), s.slate.s700()),
			bkg_selected_row: s.dl(s.prime.s700(), s.prime.s300()),
			txt_selected_row: s.dl(s.prime.s200(), s.prime.s900()),
		}
	}
}
