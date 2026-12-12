use super::input_keys as keys;
use gpui::{
	App, Bounds, ClipboardItem, Context, EntityInputHandler, EventEmitter, FocusHandle, Focusable, MouseDownEvent,
	MouseMoveEvent, MouseUpEvent, Pixels, Point, ShapedLine, SharedString, UTF16Selection, Window, point, px,
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation as _;

/// State of a single-line text input.
///
/// All ranges and offsets are UTF-8 byte offsets into `value`. UTF-16 conversion
/// only happens at the platform text input boundary (`EntityInputHandler`).
pub struct InputState {
	pub(super) focus_handle: FocusHandle,
	pub(super) value: SharedString,
	pub(super) placeholder: SharedString,
	pub(super) selected_range: Range<usize>,
	selection_reversed: bool,
	pub(super) marked_range: Option<Range<usize>>,
	is_selecting: bool,

	// -- Layout cache, written by the text element during paint
	pub(super) last_layout: Option<ShapedLine>,
	pub(super) last_bounds: Option<Bounds<Pixels>>,
	pub(super) scroll_x: Pixels,
}

/// Events for owners that need to act on edits or submission.
/// Owners that only display the value can read it during rendering instead.
pub enum InputEvent {
	Change,
	Submit,
}

/// Constructors
impl InputState {
	pub fn new(cx: &mut Context<Self>) -> Self {
		Self {
			focus_handle: cx.focus_handle(),
			value: SharedString::default(),
			placeholder: SharedString::default(),
			selected_range: 0..0,
			selection_reversed: false,
			marked_range: None,
			is_selecting: false,
			last_layout: None,
			last_bounds: None,
			scroll_x: px(0.),
		}
	}

	pub fn with_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
		self.placeholder = placeholder.into();
		self
	}
}

/// Accessors
impl InputState {
	pub fn value(&self) -> &str {
		&self.value
	}

	pub(super) fn cursor_offset(&self) -> usize {
		if self.selection_reversed {
			self.selected_range.start
		} else {
			self.selected_range.end
		}
	}
}

/// Programmatic editing
impl InputState {
	/// Replaces the full draft without applying the current selection or IME range.
	pub fn set_value(&mut self, value: &str, cx: &mut Context<Self>) {
		self.replace_text(Some(0..self.value.len()), value, cx);
	}
}

/// Action handlers
impl InputState {
	pub(super) fn left(&mut self, _: &keys::Left, _win: &mut Window, cx: &mut Context<Self>) {
		if self.selected_range.is_empty() {
			self.move_to(previous_boundary(&self.value, self.cursor_offset()), cx);
		} else {
			self.move_to(self.selected_range.start, cx);
		}
	}

	pub(super) fn right(&mut self, _: &keys::Right, _win: &mut Window, cx: &mut Context<Self>) {
		if self.selected_range.is_empty() {
			self.move_to(next_boundary(&self.value, self.cursor_offset()), cx);
		} else {
			self.move_to(self.selected_range.end, cx);
		}
	}

	pub(super) fn select_left(&mut self, _: &keys::SelectLeft, _win: &mut Window, cx: &mut Context<Self>) {
		self.select_to(previous_boundary(&self.value, self.cursor_offset()), cx);
	}

	pub(super) fn select_right(&mut self, _: &keys::SelectRight, _win: &mut Window, cx: &mut Context<Self>) {
		self.select_to(next_boundary(&self.value, self.cursor_offset()), cx);
	}

	pub(super) fn select_all(&mut self, _: &keys::SelectAll, _win: &mut Window, cx: &mut Context<Self>) {
		self.selected_range = 0..self.value.len();
		self.selection_reversed = false;
		cx.notify();
	}

	pub(super) fn home(&mut self, _: &keys::Home, _win: &mut Window, cx: &mut Context<Self>) {
		self.move_to(0, cx);
	}

	pub(super) fn end(&mut self, _: &keys::End, _win: &mut Window, cx: &mut Context<Self>) {
		self.move_to(self.value.len(), cx);
	}

	pub(super) fn backspace(&mut self, _: &keys::Backspace, _win: &mut Window, cx: &mut Context<Self>) {
		if self.selected_range.is_empty() {
			self.select_to(previous_boundary(&self.value, self.cursor_offset()), cx);
		}
		self.replace_text(None, "", cx);
	}

	pub(super) fn delete(&mut self, _: &keys::Delete, _win: &mut Window, cx: &mut Context<Self>) {
		if self.selected_range.is_empty() {
			self.select_to(next_boundary(&self.value, self.cursor_offset()), cx);
		}
		self.replace_text(None, "", cx);
	}

	pub(super) fn copy(&mut self, _: &keys::Copy, _win: &mut Window, cx: &mut Context<Self>) {
		if !self.selected_range.is_empty() {
			let text = self.value[self.selected_range.clone()].to_string();
			cx.write_to_clipboard(ClipboardItem::new_string(text));
		}
	}

	pub(super) fn cut(&mut self, _: &keys::Cut, _win: &mut Window, cx: &mut Context<Self>) {
		if !self.selected_range.is_empty() {
			let text = self.value[self.selected_range.clone()].to_string();
			cx.write_to_clipboard(ClipboardItem::new_string(text));
			self.replace_text(None, "", cx);
		}
	}

	pub(super) fn paste(&mut self, _: &keys::Paste, _win: &mut Window, cx: &mut Context<Self>) {
		if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
			// Single-line field: flatten line breaks.
			self.replace_text(None, &text.replace(['\r', '\n'], " "), cx);
		}
	}

	pub(super) fn submit(&mut self, _: &keys::Submit, _win: &mut Window, cx: &mut Context<Self>) {
		cx.emit(InputEvent::Submit);
	}

	pub(super) fn show_character_palette(
		&mut self,
		_: &keys::ShowCharacterPalette,
		win: &mut Window,
		_cx: &mut Context<Self>,
	) {
		win.show_character_palette();
	}
}

/// Mouse handlers
impl InputState {
	pub(super) fn on_mouse_down(&mut self, event: &MouseDownEvent, _win: &mut Window, cx: &mut Context<Self>) {
		self.is_selecting = true;
		let offset = self.index_for_position(event.position);
		if event.modifiers.shift {
			self.select_to(offset, cx);
		} else {
			self.move_to(offset, cx);
		}
	}

	pub(super) fn on_mouse_up(&mut self, _: &MouseUpEvent, _win: &mut Window, _cx: &mut Context<Self>) {
		self.is_selecting = false;
	}

	pub(super) fn on_mouse_move(&mut self, event: &MouseMoveEvent, _win: &mut Window, cx: &mut Context<Self>) {
		if self.is_selecting {
			self.select_to(self.index_for_position(event.position), cx);
		}
	}

	/// Blurs only when this input owns focus, so outside clicks never steal focus from another element.
	pub(super) fn on_mouse_down_out(&mut self, _: &MouseDownEvent, win: &mut Window, cx: &mut Context<Self>) {
		if self.focus_handle.is_focused(win) {
			win.blur(cx);
		}
	}
}

impl EntityInputHandler for InputState {
	fn text_for_range(
		&mut self,
		range_utf16: Range<usize>,
		actual_range: &mut Option<Range<usize>>,
		_win: &mut Window,
		_cx: &mut Context<Self>,
	) -> Option<String> {
		let range = self.range_from_utf16(&range_utf16);
		actual_range.replace(self.range_to_utf16(&range));
		Some(self.value[range].to_string())
	}

	fn selected_text_range(
		&mut self,
		_ignore_disabled_input: bool,
		_win: &mut Window,
		_cx: &mut Context<Self>,
	) -> Option<UTF16Selection> {
		Some(UTF16Selection {
			range: self.range_to_utf16(&self.selected_range),
			reversed: self.selection_reversed,
		})
	}

	fn marked_text_range(&self, _win: &mut Window, _cx: &mut Context<Self>) -> Option<Range<usize>> {
		self.marked_range.as_ref().map(|range| self.range_to_utf16(range))
	}

	fn unmark_text(&mut self, _win: &mut Window, _cx: &mut Context<Self>) {
		self.marked_range = None;
	}

	fn replace_text_in_range(
		&mut self,
		range_utf16: Option<Range<usize>>,
		new_text: &str,
		_win: &mut Window,
		cx: &mut Context<Self>,
	) {
		let range = range_utf16.map(|range| self.range_from_utf16(&range));
		self.replace_text(range, new_text, cx);
	}

	fn replace_and_mark_text_in_range(
		&mut self,
		range_utf16: Option<Range<usize>>,
		new_text: &str,
		new_selected_range_utf16: Option<Range<usize>>,
		_win: &mut Window,
		cx: &mut Context<Self>,
	) {
		let range = range_utf16.map(|range| self.range_from_utf16(&range));
		let start = self.replace_text(range, new_text, cx);

		self.marked_range = (!new_text.is_empty()).then(|| start..start + new_text.len());

		// The new selected range is relative to the inserted (marked) text.
		if let Some(selected) = new_selected_range_utf16 {
			let sel_start = start + offset_from_utf16(new_text, selected.start);
			let sel_end = start + offset_from_utf16(new_text, selected.end);
			self.selected_range = sel_start.min(sel_end)..sel_start.max(sel_end);
			self.selection_reversed = false;
		}
	}

	fn bounds_for_range(
		&mut self,
		range_utf16: Range<usize>,
		element_bounds: Bounds<Pixels>,
		_win: &mut Window,
		_cx: &mut Context<Self>,
	) -> Option<Bounds<Pixels>> {
		let line = self.last_layout.as_ref()?;
		let range = self.range_from_utf16(&range_utf16);
		let left = element_bounds.left() - self.scroll_x;

		Some(Bounds::from_corners(
			point(left + line.x_for_index(range.start), element_bounds.top()),
			point(left + line.x_for_index(range.end), element_bounds.bottom()),
		))
	}

	fn character_index_for_point(
		&mut self,
		point: Point<Pixels>,
		_win: &mut Window,
		_cx: &mut Context<Self>,
	) -> Option<usize> {
		if self.value.is_empty() {
			return Some(0);
		}
		let bounds = self.last_bounds?;
		let line = self.last_layout.as_ref()?;
		let index = line.index_for_x(point.x - bounds.left() + self.scroll_x)?;
		Some(offset_to_utf16(&self.value, index))
	}
}

impl EventEmitter<InputEvent> for InputState {}

impl Focusable for InputState {
	fn focus_handle(&self, _app: &App) -> FocusHandle {
		self.focus_handle.clone()
	}
}

// region:    --- Support

/// Selection and editing primitives
impl InputState {
	fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
		self.selected_range = offset..offset;
		self.selection_reversed = false;
		cx.notify();
	}

	fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
		if self.selection_reversed {
			self.selected_range.start = offset;
		} else {
			self.selected_range.end = offset;
		}
		if self.selected_range.end < self.selected_range.start {
			self.selection_reversed = !self.selection_reversed;
			self.selected_range = self.selected_range.end..self.selected_range.start;
		}
		cx.notify();
	}

	/// Replaces `range`, or the marked range, or the selection, collapses the selection
	/// after the inserted text, and returns the start offset of the inserted text.
	fn replace_text(&mut self, range: Option<Range<usize>>, new_text: &str, cx: &mut Context<Self>) -> usize {
		let range = range
			.or_else(|| self.marked_range.clone())
			.unwrap_or_else(|| self.selected_range.clone());

		self.value = format!("{}{new_text}{}", &self.value[..range.start], &self.value[range.end..]).into();

		let end = range.start + new_text.len();
		self.selected_range = end..end;
		self.selection_reversed = false;
		self.marked_range = None;

		cx.emit(InputEvent::Change);
		cx.notify();

		range.start
	}

	fn index_for_position(&self, position: Point<Pixels>) -> usize {
		if self.value.is_empty() {
			return 0;
		}
		let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref()) else {
			return 0;
		};
		if position.y < bounds.top() {
			return 0;
		}
		if position.y > bounds.bottom() {
			return self.value.len();
		}
		line.closest_index_for_x(position.x - bounds.left() + self.scroll_x)
	}

	fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
		offset_to_utf16(&self.value, range.start)..offset_to_utf16(&self.value, range.end)
	}

	fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
		let start = offset_from_utf16(&self.value, range_utf16.start);
		let end = offset_from_utf16(&self.value, range_utf16.end);
		start.min(end)..start.max(end)
	}
}

/// Converts a UTF-16 offset to a UTF-8 byte offset, clamped to the text length.
fn offset_from_utf16(text: &str, offset_utf16: usize) -> usize {
	let mut utf8_offset = 0;
	let mut utf16_count = 0;
	for ch in text.chars() {
		if utf16_count >= offset_utf16 {
			break;
		}
		utf16_count += ch.len_utf16();
		utf8_offset += ch.len_utf8();
	}
	utf8_offset
}

/// Converts a UTF-8 byte offset to a UTF-16 offset, clamped to the text length.
fn offset_to_utf16(text: &str, offset: usize) -> usize {
	let mut utf16_offset = 0;
	let mut utf8_count = 0;
	for ch in text.chars() {
		if utf8_count >= offset {
			break;
		}
		utf8_count += ch.len_utf8();
		utf16_offset += ch.len_utf16();
	}
	utf16_offset
}

fn previous_boundary(text: &str, offset: usize) -> usize {
	text.grapheme_indices(true)
		.rev()
		.find_map(|(ix, _)| (ix < offset).then_some(ix))
		.unwrap_or(0)
}

fn next_boundary(text: &str, offset: usize) -> usize {
	text.grapheme_indices(true)
		.find_map(|(ix, _)| (ix > offset).then_some(ix))
		.unwrap_or(text.len())
}

// endregion: --- Support

// region:    --- Tests

#[cfg(test)]
mod tests {
	type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>; // For tests.

	use super::*;

	#[test]
	fn test_comp_input_offset_utf16_round_trip() -> Result<()> {
		// -- Setup & Fixtures
		let text = "a😀é";

		// -- Exec
		let utf16_end = offset_to_utf16(text, text.len());
		let utf8_after_emoji = offset_from_utf16(text, 3);

		// -- Check
		assert_eq!(utf16_end, 4);
		assert_eq!(utf8_after_emoji, 5);
		assert_eq!(offset_from_utf16(text, utf16_end), text.len());

		Ok(())
	}

	#[test]
	fn test_comp_input_offset_from_utf16_clamped() -> Result<()> {
		// -- Setup & Fixtures
		let text = "abc";

		// -- Exec
		let offset = offset_from_utf16(text, 42);

		// -- Check
		assert_eq!(offset, text.len());

		Ok(())
	}

	#[test]
	fn test_comp_input_boundaries_graphemes() -> Result<()> {
		// -- Setup & Fixtures
		// "e" + combining acute accent forms one grapheme of 3 bytes.
		let text = "ae\u{301}b";

		// -- Exec
		let next_from_a = next_boundary(text, 1);
		let prev_from_b = previous_boundary(text, 4);

		// -- Check
		assert_eq!(next_from_a, 4);
		assert_eq!(prev_from_b, 1);
		assert_eq!(previous_boundary(text, 0), 0);
		assert_eq!(next_boundary(text, text.len()), text.len());

		Ok(())
	}
}

// endregion: --- Tests
