use super::InputState;
use gpui::{
	App, Bounds, Element, ElementId, ElementInputHandler, Entity, GlobalElementId, Hsla, InspectorElementId, LayoutId,
	PaintQuad, Pixels, ShapedLine, Style, TextAlign, TextRun, UnderlineStyle, Window, fill, point, px, relative, size,
};
use std::ops::Range;

const CURSOR_WIDTH: Pixels = px(2.);

/// Paints the input's single text line, selection, and cursor, and registers the
/// platform text input handler (including IME) for the input's focus handle.
pub(super) struct InputText {
	state: Entity<InputState>,
	placeholder_color: Hsla,
	cursor_color: Hsla,
	selection_color: Hsla,
}

pub(super) struct InputTextPrepaint {
	line: Option<ShapedLine>,
	selection: Option<PaintQuad>,
	cursor: Option<PaintQuad>,
	scroll_x: Pixels,
}

/// Constructor
impl InputText {
	pub(super) fn new(
		state: &Entity<InputState>,
		placeholder_color: Hsla,
		cursor_color: Hsla,
		selection_color: Hsla,
	) -> Self {
		Self {
			state: state.clone(),
			placeholder_color,
			cursor_color,
			selection_color,
		}
	}
}

impl Element for InputText {
	type RequestLayoutState = ();
	type PrepaintState = InputTextPrepaint;

	fn id(&self) -> Option<ElementId> {
		None
	}

	fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
		None
	}

	fn request_layout(
		&mut self,
		_id: Option<&GlobalElementId>,
		_inspector_id: Option<&InspectorElementId>,
		win: &mut Window,
		cx: &mut App,
	) -> (LayoutId, Self::RequestLayoutState) {
		let mut style = Style::default();
		style.size.width = relative(1.).into();
		style.size.height = win.line_height().into();
		(win.request_layout(style, [], cx), ())
	}

	fn prepaint(
		&mut self,
		_id: Option<&GlobalElementId>,
		_inspector_id: Option<&InspectorElementId>,
		bounds: Bounds<Pixels>,
		_request_layout: &mut Self::RequestLayoutState,
		win: &mut Window,
		cx: &mut App,
	) -> Self::PrepaintState {
		// -- Read State
		let state = self.state.read(cx);
		let selected_range = state.selected_range.clone();
		let cursor_ix = state.cursor_offset();
		let marked_range = state.marked_range.clone();
		let prev_scroll_x = state.scroll_x;
		let text_style = win.text_style();
		let (display_text, text_color) = if state.value.is_empty() {
			(state.placeholder.clone(), self.placeholder_color)
		} else {
			(state.value.clone(), text_style.color)
		};

		// -- Shape Line
		let base_run = TextRun {
			len: display_text.len(),
			font: text_style.font(),
			color: text_color,
			background_color: None,
			underline: None,
			strikethrough: None,
		};
		let runs = text_runs(base_run, display_text.len(), marked_range);
		let font_size = text_style.font_size.to_pixels(win.rem_size());
		let line = win.text_system().shape_line(display_text, font_size, &runs, None);

		// -- Horizontal Scroll
		let scroll_x = scroll_to_cursor(
			prev_scroll_x,
			line.x_for_index(cursor_ix),
			line.width,
			bounds.size.width,
		);
		let left = bounds.left() - scroll_x;

		// -- Selection or Cursor
		let (selection, cursor) = if selected_range.is_empty() {
			let cursor = fill(
				Bounds::new(
					point(left + line.x_for_index(cursor_ix), bounds.top()),
					size(CURSOR_WIDTH, bounds.size.height),
				),
				self.cursor_color,
			);
			(None, Some(cursor))
		} else {
			let selection = fill(
				Bounds::from_corners(
					point(left + line.x_for_index(selected_range.start), bounds.top()),
					point(left + line.x_for_index(selected_range.end), bounds.bottom()),
				),
				self.selection_color,
			);
			(Some(selection), None)
		};

		InputTextPrepaint {
			line: Some(line),
			selection,
			cursor,
			scroll_x,
		}
	}

	fn paint(
		&mut self,
		_id: Option<&GlobalElementId>,
		_inspector_id: Option<&InspectorElementId>,
		bounds: Bounds<Pixels>,
		_request_layout: &mut Self::RequestLayoutState,
		prepaint: &mut Self::PrepaintState,
		win: &mut Window,
		cx: &mut App,
	) {
		// -- Platform Text Input
		let focus_handle = self.state.read(cx).focus_handle.clone();
		win.handle_input(&focus_handle, ElementInputHandler::new(bounds, self.state.clone()), cx);

		// -- Paint
		if let Some(selection) = prepaint.selection.take() {
			win.paint_quad(selection);
		}

		let Some(line) = prepaint.line.take() else {
			return;
		};
		let origin = point(bounds.left() - prepaint.scroll_x, bounds.top());
		if let Err(error) = line.paint(origin, win.line_height(), TextAlign::Left, None, win, cx) {
			eprintln!("Could not paint the input text: {error}");
		}

		if focus_handle.is_focused(win)
			&& let Some(cursor) = prepaint.cursor.take()
		{
			win.paint_quad(cursor);
		}

		// -- Cache Layout (for mouse hit testing and IME bounds)
		let scroll_x = prepaint.scroll_x;
		self.state.update(cx, |state, _cx| {
			state.last_layout = Some(line);
			state.last_bounds = Some(bounds);
			state.scroll_x = scroll_x;
		});
	}
}

// region:    --- Support

/// Splits the base run so the IME marked range, if any, is underlined.
fn text_runs(base: TextRun, len: usize, marked_range: Option<Range<usize>>) -> Vec<TextRun> {
	let Some(marked) = marked_range else {
		return vec![base];
	};
	let underline = UnderlineStyle {
		color: Some(base.color),
		thickness: px(1.),
		wavy: false,
	};

	[
		TextRun {
			len: marked.start,
			..base.clone()
		},
		TextRun {
			len: marked.end - marked.start,
			underline: Some(underline),
			..base.clone()
		},
		TextRun {
			len: len.saturating_sub(marked.end),
			..base
		},
	]
	.into_iter()
	.filter(|run| run.len > 0)
	.collect()
}

/// Returns the scroll offset that keeps the cursor visible without scrolling past the text end.
fn scroll_to_cursor(scroll_x: Pixels, cursor_x: Pixels, line_width: Pixels, view_width: Pixels) -> Pixels {
	let mut scroll_x = scroll_x;
	if cursor_x < scroll_x {
		scroll_x = cursor_x;
	} else if cursor_x + CURSOR_WIDTH > scroll_x + view_width {
		scroll_x = cursor_x + CURSOR_WIDTH - view_width;
	}

	let max_scroll = (line_width + CURSOR_WIDTH - view_width).max(px(0.));
	if scroll_x > max_scroll {
		scroll_x = max_scroll;
	}
	scroll_x.max(px(0.))
}

// endregion: --- Support
