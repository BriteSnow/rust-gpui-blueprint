//! Owns the input and emits submissions without knowing which chat receives them.

use gpui::{AppContext, Context, Entity, EventEmitter, IntoElement, Render, Subscription, Window};
use gpui_component::input::{InputEvent, InputState};

/// Single-line composer with one submission path for keyboard and mouse.
pub(super) struct ChatPromptView {
	// -- States
	pub(super) input: Entity<InputState>,
	accepting_submissions: bool,
	_subs: [Subscription; 1],
}

/// A draft that the parent can route to the active conversation.
pub(super) enum ChatPromptEvent {
	Submit(String),
}

/// Constructor
impl ChatPromptView {
	/// Connects Enter to the same handler used by the Send button.
	pub(super) fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
		let input = cx.new(|cx| InputState::new(win, cx).placeholder("Write a message"));
		let subscription = cx.subscribe_in(&input, win, |this, _state, event: &InputEvent, win, cx| {
			if matches!(event, InputEvent::PressEnter { .. }) {
				this.submit(win, cx);
			}
		});

		Self {
			input,
			accepting_submissions: false,
			_subs: [subscription],
		}
	}
}

/// Draft and submission controls
impl ChatPromptView {
	/// Exchanges drafts when the parent switches conversations.
	pub(super) fn replace_draft(&mut self, draft: &str, win: &mut Window, cx: &mut Context<Self>) -> String {
		self.input.update(cx, |input, cx| {
			let previous = input.value().to_string();
			input.set_value(draft, win, cx);
			previous
		})
	}

	/// Temporarily blocks submission without preventing editing.
	pub(super) fn set_accepting_submissions(&mut self, accepting: bool, cx: &mut Context<Self>) {
		if self.accepting_submissions != accepting {
			self.accepting_submissions = accepting;
			cx.notify();
		}
	}

	/// Accepts only nonblank drafts while the parent can send.
	pub(super) fn can_submit(&self, cx: &Context<Self>) -> bool {
		self.accepting_submissions && !self.input.read(cx).value().trim().is_empty()
	}

	/// Emits the draft before clearing the input.
	pub(super) fn submit(&mut self, win: &mut Window, cx: &mut Context<Self>) {
		if !self.can_submit(cx) {
			return;
		}
		let text = self.input.read(cx).value().to_string();
		cx.emit(ChatPromptEvent::Submit(text));
		self.replace_draft("", win, cx);
	}
}

impl EventEmitter<ChatPromptEvent> for ChatPromptView {}

/// Rendering
impl Render for ChatPromptView {
	fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		self.div_composer(win, cx)
	}
}
