use crate::action::bind_zoom_shortcuts;
use crate::global::ThemeState;
use crate::view::RootView;
use crate::win;
use gpui::{App, AppContext, TitlebarOptions, WindowBounds, WindowOptions, px, size};

const INITIAL_WINDOW: (f32, f32) = (480., 280.); // (width, height)

pub fn run_app() {
	gpui_platform::application().run(start_app);
}

fn start_app(app: &mut App) {
	// -- App Setup
	app.set_global(ThemeState::default());
	bind_zoom_shortcuts(app);

	// -- Window Options
	let (width, height) = INITIAL_WINDOW;
	let bounds = win::pos_win(app, size(px(width), px(height)));
	let options = WindowOptions {
		window_bounds: Some(WindowBounds::Windowed(bounds)),
		titlebar: Some(TitlebarOptions {
			title: Some("GPUI Cooking".into()),
			..Default::default()
		}),
		..Default::default()
	};

	// -- Open Window
	if let Err(error) = app.open_window(options, |_win, app| app.new(|_cx| RootView)) {
		eprintln!("Could not open the app window: {error}");
		app.quit();
		return;
	}

	// -- Window Lifecycle
	app.activate(true);
	app.on_window_closed(|app, _win_id| {
		if app.windows().is_empty() {
			app.quit();
		}
	})
	.detach();
}
