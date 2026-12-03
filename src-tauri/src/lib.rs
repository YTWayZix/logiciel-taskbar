//! Tiroir : groupes d'applications à épingler sur la barre des tâches Windows.

pub mod cli;
mod commands;
mod foreign;
pub mod grid_icon;
mod hotkeys;
pub mod layout;
pub mod model;
pub mod platform;
mod popup;
mod session;
mod state;
pub mod store;
mod update;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};

use cli::Launch;
use model::Theme;
use state::AppState;

const MANAGER: &str = "main";
/// Émis vers la fenêtre de gestion pour sélectionner un groupe (« Modifier » dans la popup).
const SELECT_EVENT: &str = "manager:select";

pub fn show_manager(app: &AppHandle, group_id: Option<&str>) {
    if let Some(w) = app.get_webview_window(MANAGER) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        if let Some(id) = group_id {
            let _ = w.emit(SELECT_EVENT, id);
        }
    }
}

pub fn apply_theme(app: &AppHandle, theme: Theme) {
    let t = match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    };
    app.set_theme(t);
}

fn handle_launch(app: &AppHandle, launch: Launch) {
    match launch {
        Launch::Manager => show_manager(app, None),
        Launch::Open(id) => {
            if let Err(e) = popup::open(app, &id) {
                eprintln!("Popup : {e}");
                show_manager(app, None);
            }
        }
        Launch::Tray => {}
        Launch::Edit(id) => show_manager(app, Some(&id)),
        Launch::LaunchAll(id) => {
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                let state = app.state::<AppState>();
                if let Err(e) = commands::launch_group(&state, &id) {
                    state.log(&format!("Tout lancer : {e}"));
                }
            });
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    platform::init_process();
    tauri::Builder::default()
        // Toujours en premier : un second lancement doit être intercepté avant tout le reste.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            handle_launch(app, cli::parse(argv));
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--tray"]),
        ))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(hotkeys::on_shortcut)
                .build(),
        )
        .setup(|app| {
            let data = app.path().app_local_data_dir()?;
            let exe = std::env::current_exe()?;
            let state = AppState::load(&data, exe);
            let theme = state.snapshot().settings.theme;
            app.manage(state);
            app.state::<AppState>().prune_icons();
            apply_theme(app.handle(), theme);

            let open = MenuItem::with_id(app, "open", "Ouvrir Tiroir", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quitter", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            let mut tray = TrayIconBuilder::with_id("tiroir")
                .tooltip("Tiroir")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_manager(app, None),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_manager(tray.app_handle(), None);
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            // Créée d'avance : la première ouverture depuis la barre des tâches est instantanée.
            popup::create(app.handle())?;
            if let Some(w) = hotkeys::register_all(app.handle()) {
                app.state::<AppState>().log(&w);
            }
            handle_launch(app.handle(), cli::parse(std::env::args()));
            Ok(())
        })
        .on_window_event(|window, event| match (window.label(), event) {
            // Fermer la fenêtre de gestion la masque : Tiroir reste dans la zone de
            // notification pour que les popups s'ouvrent sans délai.
            (MANAGER, WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                let _ = window.hide();
            }
            (popup::LABEL, WindowEvent::Focused(false)) => popup::on_blur(window.app_handle()),
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::save_group,
            commands::delete_group,
            commands::refresh_icons,
            commands::duplicate_group,
            commands::reorder_groups,
            commands::set_settings,
            commands::resolve_paths,
            commands::resolve_start_apps,
            commands::resolve_target,
            commands::list_start_apps,
            commands::launch_app,
            commands::launch_all,
            commands::pin_group,
            commands::export_groups,
            commands::import_groups,
            commands::import_foreign,
            commands::check_update,
            commands::install_update,
            commands::get_autostart,
            commands::set_autostart,
            commands::popup_group,
            commands::popup_ready,
            commands::hide_popup,
            commands::open_manager,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de Tiroir");
}
