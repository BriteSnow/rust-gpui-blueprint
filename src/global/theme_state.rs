use gpui::{Global, Pixels, px};

const DEFAULT_REM_SIZE: Pixels = px(20.);
const REM_SIZE_STEP: Pixels = px(4.);
const MIN_REM_SIZE: Pixels = px(4.);

pub struct ThemeState {
	rem_size: Pixels,
}

/// Accessors
impl ThemeState {
	pub fn rem_size(&self) -> Pixels {
		self.rem_size
	}
}

/// Zoom adjustments
impl ThemeState {
	pub fn zoom_in(&mut self) {
		self.rem_size += REM_SIZE_STEP;
	}

	pub fn zoom_out(&mut self) {
		self.rem_size = (self.rem_size - REM_SIZE_STEP).max(MIN_REM_SIZE);
	}

	pub fn zoom_reset(&mut self) {
		self.rem_size = DEFAULT_REM_SIZE;
	}
}

impl Default for ThemeState {
	fn default() -> Self {
		Self {
			rem_size: DEFAULT_REM_SIZE,
		}
	}
}

impl Global for ThemeState {}

// region:    --- Tests

#[cfg(test)]
mod tests {
	use super::{DEFAULT_REM_SIZE, MIN_REM_SIZE, REM_SIZE_STEP, ThemeState};

	#[test]
	fn zoom_changes_rem_size_by_one_step() {
		let mut theme = ThemeState::default();

		theme.zoom_in();
		assert_eq!(theme.rem_size(), DEFAULT_REM_SIZE + REM_SIZE_STEP);

		theme.zoom_out();
		assert_eq!(theme.rem_size(), DEFAULT_REM_SIZE);
	}

	#[test]
	fn zoom_out_stops_at_the_minimum_and_reset_restores_the_default() {
		let mut theme = ThemeState::default();

		for _ in 0..8 {
			theme.zoom_out();
		}
		assert_eq!(theme.rem_size(), MIN_REM_SIZE);

		theme.zoom_reset();
		assert_eq!(theme.rem_size(), DEFAULT_REM_SIZE);
	}
}

// endregion: --- Tests
