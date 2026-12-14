//! Owns conversation selection and routes submissions from the prompt to message state.

use super::content_state::{CHAT_INDICATOR_DELAY, ChatContentState, PaneStatus};
use super::messages_view::ChatMessagesView;
use super::prompt_view::{ChatPromptEvent, ChatPromptView};
use crate::comp::Timer;
use crate::fmc::MessageFmc;
use crate::model::{Author, Id, Message};
use crate::theme::ColorsExt as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
	AppContext, Context, Entity, Focusable as _, InteractiveElement, IntoElement, ParentElement, Render,
	StatefulInteractiveElement, Styled, Subscription, Window, div, px, relative, rems, transparent_black,
};
use gpui_component::input::Input;
use std::collections::HashMap;

/// Coordinates the selected conversation, its draft, and delivery feedback.
pub struct ChatContentView {
	// -- States
	state: Entity<ChatContentState>,
	chat_id: Option<Id>,
	drafts: HashMap<Id, String>,
	sends: HashMap<Id, SendStatus>,

	// -- Subviews
	messages: Entity<ChatMessagesView>,
	prompt: Entity<ChatPromptView>,
	_subs: [Subscription; 1],
}

/// Retains failed text under its original chat even if the user navigates away.
enum SendStatus {
	Pending { timer: Timer },
	Failed { text: String, error: String },
}

/// Constructor
impl ChatContentView {
	/// Builds the content subtree and routes prompt events into the selected chat.
	pub(super) fn new(message_fmc: Entity<MessageFmc>, win: &mut Window, cx: &mut Context<Self>) -> Self {
		// -- States
		let state = cx.new(|cx| ChatContentState::new(message_fmc, cx));

		// -- Subviews
		let messages = cx.new(|_| ChatMessagesView::new(state.clone()));
		let prompt = cx.new(|cx| ChatPromptView::new(win, cx));
		let subscription = cx.subscribe(&prompt, |this, _, event: &ChatPromptEvent, cx| {
			let ChatPromptEvent::Submit(text) = event;
			this.send_message(text.clone(), cx);
		});

		Self {
			state,
			chat_id: None,
			drafts: HashMap::new(),
			sends: HashMap::new(),
			messages,
			prompt,
			_subs: [subscription],
		}
	}
}

/// Selection
impl ChatContentView {
	/// Switches the query scope and restores the draft belonging to the new chat.
	pub(super) fn set_chat(&mut self, chat_id: Option<Id>, win: &mut Window, cx: &mut Context<Self>) {
		if self.chat_id == chat_id {
			return;
		}

		let draft = chat_id.and_then(|id| self.drafts.remove(&id)).unwrap_or_default();
		let previous = self.prompt.update(cx, |prompt, cx| prompt.replace_draft(&draft, win, cx));
		if let Some(id) = self.chat_id
			&& !previous.is_empty()
		{
			self.drafts.insert(id, previous);
		}

		self.chat_id = chat_id;
		self.state.update(cx, |state, cx| state.set_chat(chat_id, cx));
		self.sync_prompt(cx);
		cx.notify();
	}
}

/// Rendering
impl Render for ChatContentView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.min_w_0()
			.min_h_0()
			.flex_1()
			.flex()
			.flex_col()
			.px(px(18.))
			.pt(px(36.))
			.pb(px(18.))
			.gap(px(12.))
			// -- Style
			.bg(cx.colors().chat.bkg)
			// -- Content
			.when(self.chat_id.is_some(), |el| {
				el.child(self.messages.clone())
					.children(self.div_send_status(cx))
					.child(self.prompt.clone())
			})
			.when(self.chat_id.is_none(), |el| el.child("No chat selected."))
	}
}

/// Sub Divs
impl ChatMessagesView {
	/// Renders the current snapshot without fetching or subscribing in the view.
	pub(super) fn div_messages(&self, state: &ChatContentState, cx: &Context<Self>) -> impl IntoElement {
		div()
			// -- Identity
			.id("chat-messages")
			// -- Layout
			.min_h_0()
			.flex_1()
			.flex()
			.flex_col()
			.gap(px(18.))
			.pt(px(24.))
			// -- Style
			.overflow_y_scroll()
			.track_scroll(&self.scroll)
			// -- Content
			.children(self.div_status(state, cx))
			.children(state.active_messages().iter().map(|message| self.div_message(message, cx)))
	}

	fn div_status(&self, state: &ChatContentState, cx: &Context<Self>) -> Option<impl IntoElement> {
		let (label, can_retry) = match state.messages_status() {
			PaneStatus::Loading if !state.show_loading() => return None, // for loading, no display for now, because flicker and speed is ok
			PaneStatus::Loading => ("Loading messages...".into(), false),
			PaneStatus::Ready if state.active_messages().is_empty() => ("No messages yet.".into(), false),
			PaneStatus::Ready => return None,
			PaneStatus::Failed(error) => (format!("Could not load messages: {error}"), true),
		};

		Some(
			div()
				// -- Layout
				.flex_none()
				.flex()
				.flex_col()
				.gap(px(4.))
				// -- Content
				.child(label)
				.when(can_retry, |el| {
					el.child(
						div()
							// -- Identity
							.id("retry-messages")
							// -- Style
							.cursor_pointer()
							// -- Content
							.child("Retry")
							// -- Behavior
							.on_click(cx.listener(|this, _, _, cx| {
								this.state.update(cx, |state, cx| state.reload_messages(cx));
							})),
					)
				}),
		)
	}

	fn div_message(&self, message: &Message, cx: &Context<Self>) -> impl IntoElement {
		let outgoing = message.author == Author::User;
		let colors = &cx.colors().chat;
		let (background, text) = if outgoing {
			(colors.bkg_outgoing, colors.txt_outgoing)
		} else {
			(colors.bkg_incoming, colors.txt_incoming)
		};

		div()
			// -- Layout
			.flex_none()
			.max_w(relative(0.87))
			.when(outgoing, |el| el.self_end())
			.when(!outgoing, |el| el.self_start())
			.px(px(16.))
			.py(px(12.))
			// -- Style
			.bg(background)
			.rounded(px(14.))
			.text_color(text)
			// -- Content
			.child(message.content.clone())
	}
}

/// Sub Divs
impl ChatPromptView {
	/// Renders the draft and its mouse submission control.
	pub(super) fn div_composer(&self, win: &Window, cx: &Context<Self>) -> impl IntoElement {
		let theme = cx.colors();
		let colors = &theme.chat;
		let focus_handle = self.input.read(cx).focus_handle(cx);
		let border_color = if focus_handle.is_focused(win) {
			theme.base.bkg_accent
		} else {
			colors.bdr_composer
		};
		let can_submit = self.can_submit(cx);

		div()
			// -- Layout
			.flex_none()
			.h(rems(2.4))
			.flex()
			.items_center()
			.justify_between()
			.gap(rems(0.4))
			.px(rems(0.6))
			// -- Style
			.bg(colors.bkg_composer)
			.border_1()
			.border_color(border_color)
			.rounded(rems(0.6))
			.text_color(colors.txt_composer_placeholder)
			// -- Content
			.child(
				div()
					// -- Layout
					.min_w_0()
					.flex_1()
					// -- Style
					.truncate()
					// -- Content
					.child(Input::new(&self.input).appearance(false).border_0().bg(transparent_black())),
			)
			.child(
				div()
					// -- Identity
					.id("send-message")
					// -- Layout
					.h(rems(1.3))
					.flex_none()
					.flex()
					.items_center()
					.px(rems(0.4))
					// -- Style
					.rounded_full()
					.bg(colors.bkg_send.opacity(if can_submit { 1. } else { 0.45 }))
					.text_color(colors.bkg_composer)
					.when(can_submit, |el| el.cursor_pointer())
					// -- Content
					.child("Send")
					// -- Behavior
					.on_click(cx.listener(|this, _, win, cx| this.submit(win, cx))),
			)
	}
}

// region:    --- Support

/// Delivery feedback and recovery
impl ChatContentView {
	fn sync_prompt(&self, cx: &mut Context<Self>) {
		let accepting = self.chat_id.is_some_and(|id| !self.sends.contains_key(&id));
		self.prompt
			.update(cx, |prompt, cx| prompt.set_accepting_submissions(accepting, cx));
	}

	fn send_message(&mut self, text: String, cx: &mut Context<Self>) {
		let Some(chat_id) = self.chat_id else {
			return;
		};
		if matches!(self.sends.get(&chat_id), Some(SendStatus::Pending { .. })) {
			return;
		}

		let Some(task) = self.state.update(cx, |state, cx| state.send_message(text.clone(), cx)) else {
			return;
		};
		self.sends.insert(
			chat_id,
			SendStatus::Pending {
				timer: Timer::new(CHAT_INDICATOR_DELAY, cx),
			},
		);
		self.sync_prompt(cx);
		cx.notify();

		cx.spawn(async move |this, cx| {
			let result = task.await;
			let _ = this.update(cx, |this, cx| {
				match result {
					Ok(_) => {
						this.sends.remove(&chat_id);
					}
					Err(error) => {
						this.sends.insert(
							chat_id,
							SendStatus::Failed {
								text,
								error: error.to_string(),
							},
						);
					}
				}
				if this.chat_id == Some(chat_id) {
					this.sync_prompt(cx);
					cx.notify();
				}
			});
		})
		.detach();
	}
}

/// Sub Divs
impl ChatContentView {
	fn div_send_status(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
		let status = self.sends.get(&self.chat_id?)?;
		let (label, failed_text) = match status {
			SendStatus::Pending { timer } if !timer.is_elapsed() => return None,
			SendStatus::Pending { .. } => ("Sending message...".into(), None),
			SendStatus::Failed { text, error } => (format!("Could not send message: {error}"), Some(text.clone())),
		};
		let chat_id = self.chat_id;

		Some(
			div()
				// -- Layout
				.flex_none()
				.flex()
				.flex_col()
				.gap(px(4.))
				// -- Content
				.child(label)
				.when_some(failed_text, |el, text| {
					el.child(
						div()
							// -- Identity
							.id("retry-send")
							// -- Style
							.cursor_pointer()
							// -- Content
							.child("Retry send")
							// -- Behavior
							.on_click(cx.listener(move |this, _, _, cx| {
								if this.chat_id == chat_id {
									this.send_message(text.clone(), cx);
								}
							})),
					)
				}),
		)
	}
}

// endregion: --- Support
