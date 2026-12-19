mod device;
mod keymap;
mod library;
mod screen;

use std::sync::Mutex;

use device::{DeviceHandle, DeviceStatus, Request, SettingsPatch};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};

/// Latest status, managed before the worker starts so no update is lost.
struct StatusState(Mutex<DeviceStatus>);

#[tauri::command]
fn get_status(status: State<'_, StatusState>) -> DeviceStatus {
    status.0.lock().expect("status lock").clone()
}

#[tauri::command]
fn refresh(device: State<'_, DeviceHandle>) {
    device.send(Request::Refresh);
}

#[tauri::command]
fn sync_clock(device: State<'_, DeviceHandle>) {
    device.send(Request::SyncClock);
}

#[tauri::command]
fn apply_settings(device: State<'_, DeviceHandle>, patch: SettingsPatch) {
    device.send(Request::Apply(patch));
}

fn status_line(s: &DeviceStatus) -> String {
    match s {
        DeviceStatus::Disconnected => "GMK87: not connected".into(),
        DeviceStatus::Bluetooth { slot } => format!("GMK87: Bluetooth {slot} (settings need the receiver or cable)"),
        DeviceStatus::Connected { link: device::Link::Receiver, .. } => "GMK87: connected over 2.4 GHz".into(),
        DeviceStatus::Connected { firmware, writable, .. } => {
            format!("GMK87 {firmware}: connected{}", if *writable { "" } else { " (read-only)" })
        }
    }
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(library::Library::open(&data_dir)?);
            let status_item = MenuItem::with_id(app, "status", status_line(&DeviceStatus::Disconnected), false, None::<&str>)?;
            let sync = MenuItem::with_id(app, "sync", "Sync clock", true, None::<&str>)?;
            let open = MenuItem::with_id(app, "open", "Open Keyboard Pimp", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&status_item, &sync, &open, &quit])?;

            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().expect("app icon").clone())
                .tooltip("Keyboard Pimp")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "sync" => app.state::<DeviceHandle>().send(Request::SyncClock),
                    "open" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            app.manage(StatusState(Mutex::new(DeviceStatus::Disconnected)));
            let handle = app.handle().clone();
            let device = device::start(move |status| {
                let _ = status_item.set_text(status_line(&status));
                *handle.state::<StatusState>().0.lock().expect("status lock") = status.clone();
                let _ = handle.emit("device-status", status);
            });
            app.manage(device);
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window keeps the app in the tray until Quit.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            refresh,
            sync_clock,
            apply_settings,
            screen::inspect_image,
            screen::create_design,
            screen::list_designs,
            screen::design_frames,
            screen::rename_design,
            screen::delete_design,
            screen::slot_record,
            screen::upload_slots,
            keymap::read_keymap,
            keymap::write_keys,
            keymap::save_keymap_backup,
            keymap::load_keymap_backup
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
