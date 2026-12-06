use crate::support::color::oklch;
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, relative};

pub struct ChatListView {
	state: ChatListState,
}

pub struct ChatListState {
	active_chat_id: String,
	chats: Vec<ChatListItem>,
}

struct ChatListItem {
	id: &'static str,
	title: &'static str,
}

/// Constructor
impl ChatListView {
	pub fn new(active_chat_id: impl Into<String>) -> Self {
		Self {
			state: ChatListState {
				active_chat_id: active_chat_id.into(),
				chats: vec![
					ChatListItem {
						id: "design-review",
						title: "Design review",
					},
					ChatListItem {
						id: "project-notes",
						title: "Project notes",
					},
					ChatListItem {
						id: "ideas",
						title: "Ideas",
					},
					ChatListItem {
						id: "weekly-sync",
						title: "Weekly sync",
					},
				],
			},
		}
	}
}

/// Rendering
impl Render for ChatListView {
	fn render(&mut self, _win: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.w(relative(0.30))
			.min_w(px(156.))
			.max_w(px(250.))
			.flex_none()
			.flex()
			.flex_col()
			.gap(px(8.))
			.px(px(16.))
			.pt(px(56.))
			// -- Style
			.bg(oklch(0.22, 0.012, 250.))
			// -- Content
			.children(self.state.chats.iter().map(|chat| self.div_chat_row(chat)))
	}
}

/// Sub Divs
impl ChatListView {
	fn div_chat_row(&self, chat: &ChatListItem) -> impl IntoElement {
		let active = self.state.active_chat_id == chat.id;
		let (background, text) = if active {
			(oklch(0.37, 0.047, 160.), oklch(0.92, 0.026, 158.))
		} else {
			(oklch(0.22, 0.012, 250.), oklch(0.72, 0.021, 250.))
		};

		div()
			// -- Layout
			.px(px(10.))
			.py(px(7.))
			// -- Style
			.bg(background)
			.rounded(px(7.))
			.text_color(text)
			.truncate()
			// -- Content
			.child(chat.title)
	}
}
