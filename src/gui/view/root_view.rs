use super::screens::{ChatScreenView, HelloScreenView};
use super::title_view::{MiniApp, TitleView};
use crate::fmc::FmcRegistry;
use crate::global::UiPrefsState;
use crate::theme::ColorsExt as _;
use gpui::{App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px};

const BORDER_WIDTH: f32 = 2.;
const INNER_RADIUS: f32 = 12.;

pub struct RootView {
	// -- Subviews
	hello: Entity<HelloScreenView>,
	chat: Entity<ChatScreenView>,
	title: Entity<TitleView>,
}

/// Constructor
impl RootView {
	pub fn new(fmcs: FmcRegistry, cx: &mut Context<Self>) -> Self {
		// -- Subviews
		let hello = cx.new(HelloScreenView::new);
		let chat = cx.new(|cx| ChatScreenView::new(fmcs, cx));
		let title = cx.new(|_| TitleView::default());
		Self { hello, chat, title }
	}
}

/// Rendering
impl Render for RootView {
	fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let app: &App = cx;
		win.set_rem_size(UiPrefsState::rem_size(app));
		let colors = &cx.colors().base;

		let mini = match self.title.read(cx).active_mini() {
			MiniApp::Hello => self.hello.clone().into_any_element(),
			MiniApp::Chat => self.chat.clone().into_any_element(),
		};

		div()
			// -- Layout
			.relative()
			.size_full()
			.p(px(BORDER_WIDTH))
			// -- Style
			.bg(colors.win_border)
			.text_color(colors.txt_primary)
			.rounded(px(INNER_RADIUS + BORDER_WIDTH))
			.text_xl()
			// -- Content
			.child(
				div()
					// -- Layout
					.size_full()
					// -- Style
					.bg(colors.win_background)
					.rounded(px(INNER_RADIUS))
					// -- Content
					.child(mini),
			)
			.child(self.title.clone())
	}
}
