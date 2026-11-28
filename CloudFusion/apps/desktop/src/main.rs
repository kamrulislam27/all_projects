//! CloudFusion Desktop Application entry point.

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let window = app.get_window("main").unwrap();
            tracing::info!("CloudFusion Desktop starting...");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            health_check,
            register_device,
            get_device_status
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn health_check() -> String {
    "ok".to_string()
}

#[tauri::command]
fn register_device(device_name: String) -> Result<String, String> {
    tracing::info!("Registering device: {}", device_name);
    Ok(format!("registered: {}", device_name))
}

#[tauri::command]
fn get_device_status() -> String {
    "offline".to_string()
}
