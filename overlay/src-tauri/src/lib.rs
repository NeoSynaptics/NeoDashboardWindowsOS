mod commands;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            commands::activate_app,
            commands::get_running_apps,
            commands::set_click_through,
            commands::raise_overlay,
        ])
        .setup(|app| {
            use tauri::Manager;
            let window = app.get_webview_window("main").unwrap();

            // Resize window to match screen width
            if let Ok(Some(monitor)) = window.current_monitor() {
                let size = monitor.size();
                let scale = monitor.scale_factor();
                let logical_width = (size.width as f64 / scale) as u32;
                let _ = window.set_size(tauri::LogicalSize::new(logical_width, 250u32));
                let _ = window.set_position(tauri::LogicalPosition::new(0i32, 0i32));
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running NeoDashboard");
}
