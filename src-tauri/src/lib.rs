mod adapters;
mod bridge;
mod data_paths;
mod session_checkpoint;
mod settings;
mod snapshots;
mod webviews;

/// Creates the control-pane window. The window used to live in tauri.conf.json, but in portable
/// mode its WebView2 user-data directory must sit next to the executable, which only a
/// programmatic builder can express.
fn create_main_window(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let builder = tauri::WebviewWindowBuilder::new(
        app,
        "main",
        tauri::WebviewUrl::App("index.html".into()),
    )
    .title("Multi-AI Chat Desktop")
    .inner_size(1280.0, 800.0)
    .min_inner_size(960.0, 640.0)
    .disable_drag_drop_handler();
    let builder = match data_paths::portable_root() {
        Some(root) => {
            data_paths::ensure_portable_dirs(&root)?;
            let data_dir = data_paths::main_webview_data_dir_for(&root);
            std::fs::create_dir_all(&data_dir)?;
            builder.data_directory(data_dir)
        }
        None => builder,
    };
    builder.build()?;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        // The feature-frozen edition intentionally uses GitHub Releases instead of a self-updater.
        .setup(|app| {
            create_main_window(app)?;
            // SPEC §5 hot-update: refresh adapters at startup and every 6h (best-effort, off the UI thread).
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                adapters::refresh_all_adapters(handle.clone(), false).await;
                let mut interval =
                    tokio::time::interval(std::time::Duration::from_secs(6 * 60 * 60));
                interval.tick().await; // consume the immediate first tick (startup run already done)
                loop {
                    interval.tick().await;
                    adapters::refresh_all_adapters(handle.clone(), false).await;
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            webviews::provider_open,
            webviews::provider_close,
            webviews::provider_show,
            webviews::provider_hide,
            webviews::provider_set_bounds,
            webviews::provider_eval,
            webviews::provider_eval_with_callback,
            webviews::provider_open_login,
            webviews::provider_open_login_external,
            webviews::provider_reload,
            webviews::provider_new_session,
            webviews::connections_get,
            webviews::dev_log,
            adapters::adapter_push,
            adapters::report_broken,
            adapters::open_adapter_issue,
            settings::settings_get,
            settings::settings_set,
            settings::export_markdown,
            settings::export_text,
            settings::open_external_url,
            snapshots::snapshot_save,
            snapshots::snapshot_list,
            snapshots::snapshot_load,
            snapshots::snapshot_delete,
            session_checkpoint::session_checkpoint_save,
            session_checkpoint::session_checkpoint_load,
            session_checkpoint::session_checkpoint_clear
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
