#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use tauri::{Emitter, Manager};
use url::Url;

const CONTENT_WEBVIEW: &str = "browser-content";
const SEARCH_ENGINE: &str = "https://duckduckgo.com/";

#[derive(Debug, Serialize)]
struct AppInfo {
    name: &'static str,
    version: &'static str,
    platform: &'static str,
}

#[derive(Clone, Debug, Serialize)]
struct PageLoadUpdate {
    url: String,
    phase: &'static str,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "Mora Browser",
        version: env!("CARGO_PKG_VERSION"),
        platform: std::env::consts::OS,
    }
}

fn normalize_target(input: &str) -> Result<Url, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("Enter a website or search phrase.".into());
    }

    let candidate = if input.chars().any(char::is_whitespace) {
        let mut search = Url::parse(SEARCH_ENGINE).expect("valid search engine URL");
        search.query_pairs_mut().append_pair("q", input);
        search
    } else {
        let with_scheme = if input.contains("://") {
            input.to_owned()
        } else {
            format!("https://{input}")
        };
        Url::parse(&with_scheme).map_err(|_| "That address is not valid.".to_owned())?
    };

    if !matches!(candidate.scheme(), "http" | "https")
        || candidate.host_str().is_none()
        || !candidate.username().is_empty()
        || candidate.password().is_some()
    {
        return Err("Only HTTP and HTTPS website addresses are supported.".into());
    }

    Ok(candidate)
}

#[tauri::command]
fn navigate(app: tauri::AppHandle, input: String) -> Result<String, String> {
    let target = normalize_target(&input)?;
    #[cfg(target_os = "linux")]
    {
        let webview = app
            .get_webview(CONTENT_WEBVIEW)
            .ok_or_else(|| "The web renderer is unavailable. Use an X11 session.".to_owned())?;
        webview
            .navigate(target.clone())
            .map_err(|e| e.to_string())?;
        webview.show().map_err(|e| e.to_string())?;
        Ok(target.to_string())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Err("The embedded renderer is currently implemented for Linux X11 only.".into())
    }
}

#[tauri::command]
fn go_back(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        app.get_webview(CONTENT_WEBVIEW)
            .ok_or_else(|| "The web renderer is unavailable.".to_owned())?
            .eval("history.back();")
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Err("The embedded renderer is currently implemented for Linux X11 only.".into())
    }
}

#[tauri::command]
fn go_forward(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        app.get_webview(CONTENT_WEBVIEW)
            .ok_or_else(|| "The web renderer is unavailable.".to_owned())?
            .eval("history.forward();")
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Err("The embedded renderer is currently implemented for Linux X11 only.".into())
    }
}

#[tauri::command]
fn reload_page(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        app.get_webview(CONTENT_WEBVIEW)
            .ok_or_else(|| "The web renderer is unavailable.".to_owned())?
            .eval("location.reload();")
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Err("The embedded renderer is currently implemented for Linux X11 only.".into())
    }
}

#[tauri::command]
fn show_home(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        app.get_webview(CONTENT_WEBVIEW)
            .ok_or_else(|| "The web renderer is unavailable.".to_owned())?
            .hide()
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Err("The embedded renderer is currently implemented for Linux X11 only.".into())
    }
}

fn main() {
    let builder = tauri::Builder::default().invoke_handler(tauri::generate_handler![
        app_info,
        navigate,
        go_back,
        go_forward,
        reload_page,
        show_home
    ]);

    #[cfg(target_os = "linux")]
    let builder = builder.setup(|app| {
        // Create a native window without an automatically attached webview,
        // then attach the trusted browser chrome and untrusted site renderer
        // as separate child webviews.
        let window = tauri::Window::builder(app, "main")
            .title("Mora Browser")
            .inner_size(1280.0, 820.0)
            .min_inner_size(880.0, 600.0)
            .center()
            .build()?;
        let app_handle = app.handle().clone();
        let scale = window.scale_factor()?;
        let size = window.inner_size()?;
        let logical_width = size.width as f64 / scale;
        let logical_height = size.height as f64 / scale;

        let chrome = tauri::webview::WebviewBuilder::new(
            "mora-chrome",
            tauri::WebviewUrl::App("index.html".into()),
        )
        .auto_resize();
        window.add_child(
            chrome,
            tauri::LogicalPosition::new(0.0, 0.0),
            tauri::LogicalSize::new(logical_width, logical_height),
        )?;

        let content = tauri::webview::WebviewBuilder::new(
            CONTENT_WEBVIEW,
            tauri::WebviewUrl::External("https://example.com".parse().expect("valid URL")),
        )
        .auto_resize()
        .on_navigation(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some()
                && url.username().is_empty()
                && url.password().is_none()
        })
        .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
        .on_permission_request(|_, _| tauri::webview::PermissionResponse::Deny)
        .on_page_load(move |_, payload| {
            let phase = match payload.event() {
                tauri::webview::PageLoadEvent::Started => "started",
                tauri::webview::PageLoadEvent::Finished => "finished",
            };
            let _ = app_handle.emit(
                "browser-page-load",
                PageLoadUpdate {
                    url: payload.url().to_string(),
                    phase,
                },
            );
        })
        .on_document_title_changed(|app_webview, title| {
            let _ = app_webview.emit("browser-title", title);
        });

        let content_height = (logical_height - 149.0).max(100.0);
        let webview = window.add_child(
            content,
            tauri::LogicalPosition::new(0.0, 149.0),
            tauri::LogicalSize::new(logical_width, content_height),
        )?;
        webview.hide()?;
        Ok(())
    });

    builder
        .run(tauri::generate_context!())
        .expect("failed to run Mora Browser");
}

#[cfg(test)]
mod tests {
    use super::{app_info, normalize_target};

    #[test]
    fn app_info_has_expected_identity() {
        let info = app_info();
        assert_eq!(info.name, "Mora Browser");
        assert!(!info.version.is_empty());
        assert!(!info.platform.is_empty());
    }

    #[test]
    fn adds_https_to_bare_domains() {
        assert_eq!(
            normalize_target("example.com").unwrap().as_str(),
            "https://example.com/"
        );
    }

    #[test]
    fn converts_search_phrases_to_search_urls() {
        let url = normalize_target("privacy browser").unwrap();
        assert_eq!(url.host_str(), Some("duckduckgo.com"));
        assert_eq!(
            url.query_pairs().find(|(key, _)| key == "q").unwrap().1,
            "privacy browser"
        );
    }

    #[test]
    fn rejects_non_web_schemes_and_embedded_credentials() {
        assert!(normalize_target("file:///etc/passwd").is_err());
        assert!(normalize_target("javascript:alert(1)").is_err());
        assert!(normalize_target("https://user:pass@example.com").is_err());
    }
}
