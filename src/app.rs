use crate::action::{bind_color_mode_shortcut, bind_zoom_shortcuts};
use crate::assets::AppAssets;
use crate::global::UiPrefsState;
use crate::theme::ThemeColors;
use crate::view::RootView;
use crate::win;
use gpui::{App, AppContext, TitlebarOptions, WindowBounds, WindowOptions, point, px, size};
// use gpui_component_assets::Assets;

const INITIAL_WINDOW: (f32, f32) = (640., 380.); // (width, height)
pub const TITLEBAR_H: f32 = 36.;
const TRAFFIC_LIGHT_H: f32 = 14.;

pub fn run_app() {
	gpui_platform::application().with_assets(AppAssets).run(start_app);
}

fn start_app(app: &mut App) {
	// -- App Setup
	gpui_component::init(app);
	UiPrefsState::init(app);
	ThemeColors::init(app);
	bind_zoom_shortcuts(app);
	bind_color_mode_shortcut(app);

	// -- Window Options
	let (width, height) = INITIAL_WINDOW;
	let bounds = win::pos_win(app, size(px(width), px(height)));
	let options = WindowOptions {
		window_bounds: Some(WindowBounds::Windowed(bounds)),
		titlebar: Some(TitlebarOptions {
			appears_transparent: true,
			traffic_light_position: Some(point(px(12.), px((TITLEBAR_H - TRAFFIC_LIGHT_H) / 2.))),
			..Default::default()
		}),
		..Default::default()
	};

	// -- Open Window
	if let Err(error) = app.open_window(
		options,
		//
		|win, app| {
			let view = app.new(|cx| RootView::new(win, cx));
			app.new(|cx| gpui_component::Root::new(view, win, cx))
		},
	) {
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
