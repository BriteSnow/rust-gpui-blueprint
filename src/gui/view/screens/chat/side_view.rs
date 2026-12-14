//! Owns the chat list and selection, and reports selection changes to the screen.

use crate::fmc::{ChatEvent, ChatFmc};
use crate::model::{Chat, Id};
use crate::theme::ColorsExt as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
	Context, Entity, EventEmitter, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
	Styled, Subscription, Window, div, px,
};

const SIDEBAR_WIDTH_IN_REMS: f32 = 8.;
const SIDEBAR_MIN_WIDTH_PX: f32 = 200.;
const SIDEBAR_MAX_WIDTH_PX: f32 = 320.;

/// Sidebar data, selection, and chat list rendering.
pub struct ChatSideView {
	// -- States
	chat_fmc: Entity<ChatFmc>,
	chats: Vec<Chat>,
	selected: Option<Id>,
	status: PaneStatus,
	generation: u64,
	_subs: [Subscription; 1],
}

/// Reports selection, including when a refresh leaves no conversation to display.
#[derive(Clone, Copy)]
pub(super) enum ChatSideEvent {
	Selected(Option<Id>),
}

enum PaneStatus {
	Loading,
	Ready,
	Failed(String),
}

/// Constructor
impl ChatSideView {
	/// Starts the list query and refreshes after committed chat changes.
	pub(super) fn new(chat_fmc: Entity<ChatFmc>, cx: &mut Context<Self>) -> Self {
		let subscription = cx.subscribe(&chat_fmc, |this, _, _: &ChatEvent, cx| this.reload_chats(cx));
		let mut this = Self {
			chat_fmc,
			chats: Vec::new(),
			selected: None,
			status: PaneStatus::Ready,
			generation: 0,
			_subs: [subscription],
		};
		this.reload_chats(cx);
		this
	}
}

/// Selection events
impl EventEmitter<ChatSideEvent> for ChatSideView {}

/// Rendering
impl Render for ChatSideView {
	fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let active_chat_id = self.selected;
		let sidebar_width = (win.rem_size() * SIDEBAR_WIDTH_IN_REMS)
			.max(px(SIDEBAR_MIN_WIDTH_PX))
			.min(px(SIDEBAR_MAX_WIDTH_PX));

		div()
			// -- Layout
			.w(sidebar_width)
			.flex_none()
			.flex()
			.flex_col()
			.gap(px(8.))
			.px(px(16.))
			.pt(px(56.))
			// -- Style
			.bg(cx.colors().side_bar.bkg)
			// -- Content
			.children(self.div_status(cx))
			.children(
				self.chats
					.iter()
					.map(|chat| self.div_chat_row(chat, Some(chat.id) == active_chat_id, cx)),
			)
	}
}

/// Sub Divs
impl ChatSideView {
	fn div_status(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
		let (label, can_retry) = match &self.status {
			PaneStatus::Loading => ("Loading chats...".into(), false),
			PaneStatus::Ready if self.chats.is_empty() => ("No chats yet.".into(), false),
			PaneStatus::Ready => return None,
			PaneStatus::Failed(error) => (format!("Could not load chats: {error}"), true),
		};

		Some(
			div()
				// -- Layout
				.flex()
				.flex_col()
				.gap(px(4.))
				// -- Content
				.child(label)
				.when(can_retry, |el| {
					el.child(
						div()
							// -- Identity
							.id("retry-chats")
							// -- Style
							.cursor_pointer()
							// -- Content
							.child("Retry")
							// -- Behavior
							.on_click(cx.listener(|this, _, _, cx| {
								this.reload_chats(cx);
							})),
					)
				}),
		)
	}

	fn div_chat_row(&self, chat: &Chat, active: bool, cx: &Context<Self>) -> impl IntoElement {
		let id = chat.id;
		let colors = &cx.colors().side_bar;
		let (background, text) = if active {
			(colors.bkg_selected_row, colors.txt_selected_row)
		} else {
			(colors.bkg, colors.txt_row)
		};

		div()
			// -- Identity
			.id(id.to_string())
			// -- Layout
			.px(px(10.))
			.py(px(7.))
			// -- Style
			.bg(background)
			.rounded(px(7.))
			.text_color(text)
			.truncate()
			.cursor_pointer()
			// -- Content
			.child(chat.title.clone())
			// -- Behavior
			.on_click(cx.listener(move |this, _, _, cx| {
				if this.chats.iter().any(|chat| chat.id == id) && this.set_selected(Some(id), cx) {
					cx.notify();
				}
			}))
	}
}

// region:    --- Support

/// List refresh and selection reconciliation
impl ChatSideView {
	fn reload_chats(&mut self, cx: &mut Context<Self>) {
		self.generation += 1;
		let generation = self.generation;
		self.status = PaneStatus::Loading;
		let task = self.chat_fmc.read(cx).list(None, cx);
		cx.notify();

		cx.spawn(async move |this, cx| {
			let result = task.await;
			let _ = this.update(cx, |this, cx| {
				if this.generation != generation {
					return;
				}

				this.status = match result {
					Ok(chats) => {
						this.chats = chats;
						let selected = this
							.selected
							.filter(|id| this.chats.iter().any(|chat| chat.id == *id))
							.or_else(|| this.chats.first().map(|chat| chat.id));
						this.set_selected(selected, cx);
						PaneStatus::Ready
					}
					Err(error) => PaneStatus::Failed(error.to_string()),
				};
				cx.notify();
			});
		})
		.detach();
	}

	fn set_selected(&mut self, selected: Option<Id>, cx: &mut Context<Self>) -> bool {
		if self.selected == selected {
			return false;
		}

		self.selected = selected;
		cx.emit(ChatSideEvent::Selected(selected));
		true
	}
}

// endregion: --- Support
