use tauri::{TitleBarStyle, WebviewUrl, WebviewWindowBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let url_arg = std::env::args().nth(1);

            let webview_url = match &url_arg {
                Some(url) if url.starts_with("http://") || url.starts_with("https://") => {
                    WebviewUrl::External(url.parse().unwrap())
                }
                _ => WebviewUrl::default(),
            };

            let win_builder = WebviewWindowBuilder::new(app, "main", webview_url)
                .title("Microme")
                .inner_size(900.0, 700.0);

            #[cfg(target_os = "macos")]
            let win_builder = win_builder.title_bar_style(TitleBarStyle::Overlay);

            win_builder.build().unwrap();

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
