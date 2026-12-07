use crate::app::TITLEBAR_H;
use crate::assets::AppIcon;
use crate::global::UiPrefsState;
use crate::theme::ColorsExt as _;
use gpui::{
	Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Render, StatefulInteractiveElement, Styled,
	Transformation, Window, div, percentage, px,
};
use gpui_component::ThemeMode;

const SWITCHER_W: f32 = 120.;
const TITLEBAR_BUTTON_D: f32 = 22.;
const TITLEBAR_BUTTON_INSET_Y: f32 = (TITLEBAR_H - TITLEBAR_BUTTON_D) / 2.;

pub struct TitleView {
	active_mini: MiniApp,
	switcher_open: bool,
}

impl Default for TitleView {
	fn default() -> Self {
		Self {
			active_mini: MiniApp::Chat,
			switcher_open: false,
		}
	}
}

/// Accessors
impl TitleView {
	pub fn active_mini(&self) -> MiniApp {
		self.active_mini
	}
}

impl Render for TitleView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.absolute()
			.top_0()
			.left_0()
			.right_0()
			.flex()
			.items_start()
			// -- Content
			.child(self.div_titlebar_drag_area())
			.child(self.div_switcher(cx))
			.child(
				div()
					// -- Layout
					.flex_1()
					.flex()
					.items_start()
					.pr(px(6.))
					// -- Content
					.child(self.div_titlebar_drag_area())
					.child(self.div_theme_toggle(cx)),
			)
	}
}

/// Sub Divs
impl TitleView {
	fn div_titlebar_drag_area(&self) -> impl IntoElement {
		div()
			// -- Layout
			.flex_1()
			.h(px(TITLEBAR_H))
			// -- Behavior
			.on_mouse_down(MouseButton::Left, |_event, win, _app| win.start_window_move())
	}

	fn div_theme_toggle(&self, cx: &Context<Self>) -> impl IntoElement {
		let colors = &cx.colors().base;
		let icon = match UiPrefsState::color_mode(cx) {
			ThemeMode::Dark => AppIcon::theme_dark(),
			ThemeMode::Light => AppIcon::theme_light(),
		};
		let hover_background = colors.bkg_hover;

		div()
			// -- Identity
			.id("theme-toggle")
			// -- Layout
			.mt(px(TITLEBAR_BUTTON_INSET_Y))
			.size(px(TITLEBAR_BUTTON_D))
			.flex_none()
			.flex()
			.items_center()
			.justify_center()
			// -- Style
			.bg(colors.bkg_switcher)
			.rounded_full()
			.cursor_pointer()
			// -- Content
			.child(icon.size(px(12.)).text_color(colors.ico_default))
			// -- Behavior
			.hover(move |style| style.bg(hover_background))
			.on_click(|_event, _win, app| UiPrefsState::toggle_color_mode(app))
	}

	fn div_switcher(&self, cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.w(px(SWITCHER_W))
			.flex_none()
			.flex()
			.flex_col()
			.items_center()
			.pt(px(TITLEBAR_BUTTON_INSET_Y))
			.gap(px(4.))
			// -- Content
			.child(self.div_switcher_button(cx))
			.children(self.switcher_open.then(|| self.div_mini_menu(cx)))
			// -- Behavior
			.on_mouse_down_out(cx.listener(|this, _event, _win, cx| {
				if this.switcher_open {
					this.switcher_open = false;
					cx.notify();
				}
			}))
	}

	fn div_switcher_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
		let colors = &cx.colors().base;
		let icon = AppIcon::chevron_down().size(px(12.)).text_color(colors.ico_default);
		let icon = if self.switcher_open {
			icon.with_transformation(Transformation::rotate(percentage(0.5)))
		} else {
			icon
		};

		div()
			// -- Identity
			.id("mini-switcher")
			// -- Layout
			.w(px(TITLEBAR_BUTTON_D))
			.h(px(TITLEBAR_BUTTON_D))
			.flex()
			.items_center()
			.justify_center()
			// -- Style
			.bg(colors.bkg_switcher)
			.rounded_full()
			.cursor_pointer()
			// -- Content
			.child(icon)
			// -- Behavior
			.on_click(cx.listener(|this, _event, _win, cx| {
				this.switcher_open = !this.switcher_open;
				cx.notify();
			}))
	}

	fn div_mini_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
		let background = cx.colors().base.bkg_switcher;

		div()
			// -- Layout
			.w_full()
			.p(px(6.))
			.flex()
			.flex_col()
			.gap(px(2.))
			// -- Style
			.bg(background)
			.rounded(px(6.))
			// -- Content
			.child(self.div_mini_option("Hello", MiniApp::Hello, cx))
			.child(self.div_mini_option("Chat", MiniApp::Chat, cx))
	}

	fn div_mini_option(&self, label: &'static str, mini: MiniApp, cx: &mut Context<Self>) -> impl IntoElement {
		let colors = &cx.colors().base;
		let (background, hover_background, text_color, icon_color) = if self.active_mini == mini {
			(
				colors.bkg_selected,
				colors.bkg_selected_hover,
				colors.txt_selected,
				colors.ico_active,
			)
		} else {
			(
				colors.bkg_switcher,
				colors.bkg_hover,
				colors.txt_switcher_inactive,
				colors.ico_default,
			)
		};
		let icon = match mini {
			MiniApp::Hello => AppIcon::home(),
			MiniApp::Chat => AppIcon::chat(),
		}
		.size(px(16.))
		.flex_none()
		.text_color(icon_color);

		div()
			// -- Identity
			.id(label)
			// -- Layout
			.flex()
			.items_center()
			.gap(px(8.))
			.px(px(10.))
			.py(px(7.))
			// -- Style
			.bg(background)
			.rounded(px(4.))
			.text_color(text_color)
			.text_size(px(16.))
			.line_height(px(20.))
			.font_weight(gpui::FontWeight::BOLD)
			.cursor_pointer()
			// -- Content
			.child(icon)
			.child(label)
			// -- Behavior
			.hover(move |style| style.bg(hover_background))
			.on_click(cx.listener(move |this, _event, _win, cx| {
				this.active_mini = mini;
				this.switcher_open = false;
				cx.notify();
			}))
	}
}

// region:    --- Support

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MiniApp {
	Hello,
	Chat,
}

// endregion: --- Support
