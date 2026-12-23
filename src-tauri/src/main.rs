#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;

#[derive(Debug, Serialize)]
struct AppInfo {
    name: &'static str,
    version: &'static str,
    platform: &'static str,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "Mora Browser",
        version: env!("CARGO_PKG_VERSION"),
        platform: std::env::consts::OS,
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!())
        .expect("failed to run Mora Browser");
}

#[cfg(test)]
mod tests {
    use super::app_info;

    #[test]
    fn app_info_has_expected_identity() {
        let info = app_info();
        assert_eq!(info.name, "Mora Browser");
        assert!(!info.version.is_empty());
        assert!(!info.platform.is_empty());
    }
}
