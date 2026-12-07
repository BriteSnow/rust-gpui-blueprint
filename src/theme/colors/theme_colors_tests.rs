	type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

	use super::*;
	use crate::support::color::oklch;
	use gpui::Hsla;
	use palette::{FromColor, Hsl, Srgb};

	#[test]
	fn semantic_tokens_use_standard_scale_steps() {
		let scheme = ColorScheme::default_dark();
		let colors = ThemeColors::from_scheme(&scheme);

		assert_eq!(colors.chat.bkg, scheme.slate.s850());
		assert_eq!(colors.side_bar.bkg, scheme.slate.s900());
		assert_eq!(colors.chat.bkg_send, scheme.prime.s300());
		assert_eq!(colors.chat.txt_incoming, scheme.slate.s300());
		assert_eq!(colors.chat.txt_composer_placeholder, scheme.slate.s400());
		assert_eq!(colors.chat.bkg_incoming, scheme.slate.s800());
		assert_eq!(colors.base.bkg_hover, scheme.slate.s800());
	}

	#[test]
	fn sidebar_selection_uses_the_shared_selection_colors() {
		let colors = ThemeColors::from_scheme(&ColorScheme::default_dark());

		assert_eq!(colors.side_bar.bkg_selected_row, colors.base.bkg_selected);
		assert_eq!(colors.side_bar.txt_selected_row, colors.base.txt_selected);
	}

	#[test]
	fn test_theme_colors_from_scheme_light_mappings() -> Result<()> {
		// -- Setup & Fixtures
		let scheme = ColorScheme::default_light();

		// -- Exec
		let colors = ThemeColors::from_scheme(&scheme);

		// -- Check
		assert_eq!(colors.base.win_background, scheme.chrome.s050());
		assert_eq!(colors.chat.bkg, oklch(1., 0., 0.));
		assert_eq!(colors.side_bar.bkg, scheme.slate.s150());
		assert_eq!(colors.chat.bkg_incoming, scheme.slate.s200());
		assert_eq!(colors.chat.bkg_send, scheme.prime.s500());
		assert_eq!(colors.side_bar.bkg_selected_row, colors.base.bkg_selected);
		assert_eq!(colors.side_bar.txt_selected_row, colors.base.txt_selected);
		Ok(())
	}

	#[test]
	fn test_theme_colors_from_scheme_light_surface_contrast() -> Result<()> {
		// -- Setup & Fixtures
		let shared_slate = ColorScheme::default_dark().slate;

		// -- Exec
		let current = ThemeColors::from_scheme(&ColorScheme::default_light());

		// -- Check
		let pane = relative_luminance(current.chat.bkg);
		let sidebar = relative_luminance(current.side_bar.bkg);
		let incoming = relative_luminance(current.chat.bkg_incoming);
		let outgoing = relative_luminance(current.chat.bkg_outgoing);

		assert!(incoming < relative_luminance(shared_slate.s200()));
		assert!(outgoing < relative_luminance(shared_slate.s300()));
		assert!(pane > sidebar && sidebar > incoming && incoming > outgoing);
		Ok(())
	}

	#[test]
	fn test_theme_colors_from_scheme_text_contrast() -> Result<()> {
		// -- Setup & Fixtures
		let schemes = [("dark", ColorScheme::default_dark()), ("light", ColorScheme::default_light())];

		// -- Exec & Check
		for (mode, scheme) in schemes {
			let ThemeColors { base, chat, side_bar } = ThemeColors::from_scheme(&scheme);
			let pairs = [
				("window", base.txt_primary, base.win_background),
				("switcher", base.txt_switcher_inactive, base.bkg_switcher),
				("switcher hover", base.txt_switcher_inactive, base.bkg_hover),
				("switcher selected", base.txt_selected, base.bkg_selected),
				("switcher selected hover", base.txt_selected, base.bkg_selected_hover),
				("chat", chat.txt, chat.bkg),
				("outgoing message", chat.txt_outgoing, chat.bkg_outgoing),
				("incoming message", chat.txt_incoming, chat.bkg_incoming),
				("composer placeholder", chat.txt_composer_placeholder, chat.bkg_composer),
				("sidebar row", side_bar.txt_row, side_bar.bkg),
				(
					"sidebar selected row",
					side_bar.txt_selected_row,
					side_bar.bkg_selected_row,
				),
			];

			for (name, foreground, background) in pairs {
				let fg = relative_luminance(foreground);
				let bg = relative_luminance(background);
				let ratio = (fg.max(bg) + 0.05) / (fg.min(bg) + 0.05);
				assert!(ratio >= 4.5, "{mode} {name} contrast is {ratio:.2}:1");
			}
		}
		Ok(())
	}

	// -- Test Support

	fn relative_luminance(color: Hsla) -> f32 {
		let rgb: Srgb = Srgb::from_color(Hsl::new(color.h * 360.0, color.s, color.l));
		let linear = rgb.into_linear();
		0.2126 * linear.red + 0.7152 * linear.green + 0.0722 * linear.blue
	}
