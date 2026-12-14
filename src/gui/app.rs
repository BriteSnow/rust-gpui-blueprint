use crate::action::{bind_color_mode_shortcut, bind_zoom_shortcuts};
use crate::assets::AppAssets;
use crate::comp::bind_input_keys;
use crate::fmc::FmcRegistry;
use crate::global::UiPrefsState;
use crate::model::{self, ModelManager, dev_seed_db};
use crate::theme::ThemeColors;
use crate::view::RootView;
use crate::win;
use gpui::{App, AppContext, TitlebarOptions, WindowBounds, WindowOptions, point, px, size};
use tokio::runtime::{Builder, Handle};

const INITIAL_WINDOW: (f32, f32) = (640., 380.); // (width, height)
pub const TITLEBAR_H: f32 = 36.;
const TRAFFIC_LIGHT_H: f32 = 14.;

pub fn run_app() {
	// -- Tokio Runtime Startup (for model for now)
	let tokio_runtime = match Builder::new_multi_thread().build() {
		Ok(tokio_runtime) => tokio_runtime,
		Err(error) => {
			eprintln!("Could not start the model runtime: {error}");
			return;
		}
	};
	let tokio_rt_handle = tokio_runtime.handle().clone();

	// -- GPUI Application Lifecycle
	gpui_platform::application()
		.with_assets(AppAssets)
		.run(move |app| start_app(app, tokio_rt_handle));

	// On macOS, run() usually never returns (quit ends the process), so this line may not run;
	// the runtime stays alive for the app's lifetime either way. On Linux/Windows, run() returns
	// after quit and this drops the runtime.
	drop(tokio_runtime);
}

// region:    --- Support

fn start_app(app: &mut App, tokio_rt_handle: Handle) {
	// -- App Setup
	gpui_component::init(app);
	UiPrefsState::init(app);
	ThemeColors::init(app);
	bind_zoom_shortcuts(app);
	bind_color_mode_shortcut(app);
	bind_input_keys(app);

	// -- Model Handoff to UI
	app.spawn(async move |cx| {
		// -- init the ModelManager with Tokio runtime
		let mm = match init_model(tokio_rt_handle).await {
			Ok(mm) => mm,
			Err(error) => {
				eprintln!("Could not initialize the demo model: {error}");
				cx.update(|app| app.quit());
				return;
			}
		};

		// -- Fmcs + Event Bridge + Window (on GPUI scheduler)
		cx.update(|app| {
			// get the tokio broadcast model change event
			let changes = mm.subscribe_changes();

			// build Fmc registry, and start event bridge
			let fmcs = FmcRegistry::new(app, mm);
			fmcs.spawn_event_bridge(app, changes);

			// open root window
			open_root_window(app, fmcs);
		});
	})
	.detach();
}

// The store uses the Tokio handle to open SQLite and run queries via spawn_blocking
// (through Db::run for schema and seed writes), so awaiting this on GPUI does not block the UI.
async fn init_model(runtime: Handle) -> model::Result<ModelManager> {
	let mm = ModelManager::new(runtime).await?;
	dev_seed_db(&mm).await?;
	Ok(mm)
}

fn open_root_window(app: &mut App, fmcs: FmcRegistry) {
	// -- Window Options
	let (width, height) = INITIAL_WINDOW;
	let bounds = win::pos_win(app, size(px(width), px(height)));
	let options = WindowOptions {
		window_bounds: Some(WindowBounds::Windowed(bounds)),
		titlebar: Some(TitlebarOptions {
			appears_transparent: true,
			// mac only (Other platforms ignore traffic_light_position.)
			traffic_light_position: Some(point(px(12.), px((TITLEBAR_H - TRAFFIC_LIGHT_H) / 2.))),
			..Default::default()
		}),
		..Default::default()
	};

	// -- Open Window
	let open_task = app.open_window(
		options,
		//
		move |win, app| {
			let view = app.new(|cx| RootView::new(fmcs, win, cx));
			app.new(|cx| gpui_component::Root::new(view, win, cx))
		},
	);

	app.spawn(async move |cx| {
		let result = open_task.await;
		cx.update(|app| match result {
			Ok(_) => setup_window_lifecycle(app),
			Err(error) => {
				eprintln!("Could not open the app window: {error}");
				app.quit();
			}
		});
	})
	.detach();
}

fn setup_window_lifecycle(app: &mut App) {
	// -- Window Lifecycle
	// macOS: bring the app to the front so the first click isn't swallowed.
	app.activate(true);

	// macOS keeps apps running with no windows by default; quit explicitly when the last
	// window closes. (Linux/Windows apps typically exit anyway.)
	app.on_window_closed(|app, _win_id| {
		if app.windows().is_empty() {
			app.quit();
		}
	})
	.detach();
}

// endregion: --- Support
