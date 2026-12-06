use super::minis::{ChatMiniView, HelloMiniView};
use crate::app::TITLEBAR_H;
use crate::global::ThemeState;
use crate::support::color::oklch;
use gpui::{
	App, AppContext, Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
	StatefulInteractiveElement, Styled, Window, div, px,
};

const BORDER_WIDTH: f32 = 2.;
const INNER_RADIUS: f32 = 12.;
const SWITCHER_W: f32 = 76.;
const SWITCHER_BUTTON_D: f32 = 22.;

pub struct RootView {
	active_mini: MiniApp,
	switcher_open: bool,

	// -- Subviews
	hello: Entity<HelloMiniView>,
	chat: Entity<ChatMiniView>,
}

/// Constructor
impl RootView {
	pub fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
		// -- Subviews
		let hello = cx.new(|cx| HelloMiniView::new(win, cx));
		let chat = cx.new(|_| ChatMiniView);
		Self {
			active_mini: MiniApp::Hello,
			switcher_open: false,
			hello,
			chat,
		}
	}
}

/// Rendering
impl Render for RootView {
	fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let app: &App = cx;
		win.set_rem_size(app.global::<ThemeState>().rem_size());

		let mini = match self.active_mini {
			MiniApp::Hello => self.hello.clone().into_any_element(),
			MiniApp::Chat => self.chat.clone().into_any_element(),
		};

		div()
			// -- Layout
			.relative()
			.size_full()
			.p(px(BORDER_WIDTH))
			// -- Style
			.bg(oklch(0.13, 0., 0.))
			.text_color(oklch(0.95, 0.015, 200.))
			.rounded(px(INNER_RADIUS + BORDER_WIDTH))
			.text_xl()
			// -- Content
			.child(
				div()
					// -- Layout
					.size_full()
					.pt(px(TITLEBAR_H))
					// -- Style
					.bg(oklch(0.22, 0.025, 255.))
					.rounded(px(INNER_RADIUS))
					// -- Content
					.child(mini),
			)
			.child(self.div_titlebar(cx))
	}
}

/// Sub Divs
impl RootView {
	fn div_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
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
			.child(self.div_titlebar_drag_area())
	}

	fn div_titlebar_drag_area(&self) -> impl IntoElement {
		div()
			// -- Layout
			.flex_1()
			.h(px(TITLEBAR_H))
			// -- Behavior
			.on_mouse_down(MouseButton::Left, |_event, win, _app| win.start_window_move())
	}

	fn div_switcher(&self, cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.w(px(SWITCHER_W))
			.flex_none()
			.flex()
			.flex_col()
			.items_center()
			.pt(px(4.))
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
		div()
			// -- Identity
			.id("mini-switcher")
			// -- Layout
			.w(px(SWITCHER_BUTTON_D))
			.h(px(SWITCHER_BUTTON_D))
			.flex()
			.items_center()
			.justify_center()
			// -- Style
			.bg(oklch(0.10, 0., 0.))
			.rounded_full()
			.text_size(px(12.))
			.line_height(px(16.))
			.font_weight(gpui::FontWeight::BOLD)
			.cursor_pointer()
			// -- Content
			.child("V")
			// -- Behavior
			.on_click(cx.listener(|this, _event, _win, cx| {
				this.switcher_open = !this.switcher_open;
				cx.notify();
			}))
	}

	fn div_mini_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.w_full()
			.p(px(4.))
			.flex()
			.flex_col()
			// -- Style
			.bg(oklch(0.10, 0., 0.))
			.rounded(px(6.))
			// -- Content
			.child(self.div_mini_option("Hello", MiniApp::Hello, cx))
			.child(self.div_mini_option("Chat", MiniApp::Chat, cx))
	}

	fn div_mini_option(&self, label: &'static str, mini: MiniApp, cx: &mut Context<Self>) -> impl IntoElement {
		let color = if self.active_mini == mini {
			oklch(0.95, 0.015, 200.)
		} else {
			oklch(0.65, 0., 0.)
		};

		div()
			// -- Identity
			.id(label)
			// -- Layout
			.px(px(6.))
			.py(px(3.))
			// -- Style
			.text_color(color)
			.text_size(px(16.))
			.line_height(px(20.))
			.font_weight(gpui::FontWeight::BOLD)
			.cursor_pointer()
			// -- Content
			.child(label)
			// -- Behavior
			.on_click(cx.listener(move |this, _event, _win, cx| {
				this.active_mini = mini;
				this.switcher_open = false;
				cx.notify();
			}))
	}
}

// region:    --- Support

#[derive(Clone, Copy, PartialEq, Eq)]
enum MiniApp {
	Hello,
	Chat,
}

// endregion: --- Support
