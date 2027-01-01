mod commands;
mod jobs;
mod tray;

use jdeck_core::config::ConfigStore;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            use tauri::Manager;
            let store = ConfigStore::user_default()?;
            store.initialize()?;
            let Some(instance_lock) = jdeck_core::desktop::InstanceLock::try_acquire(&store)?
            else {
                #[cfg(target_os = "windows")]
                jdeck_core::desktop::focus_existing_jdeck_window();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
                app.handle().exit(0);
                return Ok(());
            };
            app.manage(instance_lock);
            app.manage(store);
            app.manage(jobs::Runtime::default());
            tray::create(app)?;
            commands::apply_config(app.handle(), &app.state::<ConfigStore>().load()?);
            if std::env::args().any(|argument| argument == "--background") {
                if let Some(window) = app.get_webview_window("main") {
                    window.hide()?;
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                use tauri::Manager;
                if window
                    .state::<ConfigStore>()
                    .load()
                    .map(|config| config.close_to_tray)
                    .unwrap_or(false)
                {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    api.prevent_close();
                    jobs::request_exit(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_config,
            commands::list_projects,
            commands::inspect_project,
            commands::bind_project,
            commands::bind_project_maven,
            commands::bind_project_gradle,
            commands::bind_project_tag,
            commands::unbind_project,
            commands::write_project_jdeck_json,
            commands::open_project_directory,
            commands::maven_status,
            commands::list_mavens,
            commands::active_maven,
            commands::maven_catalog,
            commands::import_maven,
            commands::install_maven,
            commands::cancel_maven_install,
            commands::update_maven_meta,
            commands::activate_maven,
            commands::remove_maven,
            commands::open_maven_directory,
            commands::update_maven_settings,
            commands::list_maven_backups,
            commands::restore_maven_backup,
            commands::gradle_status,
            commands::apply_gradle_mirror,
            commands::restore_gradle_backup,
            commands::list_gradles,
            commands::active_gradle,
            commands::gradle_catalog,
            commands::import_gradle,
            commands::install_gradle,
            commands::cancel_gradle_install,
            commands::update_gradle_meta,
            commands::activate_gradle,
            commands::remove_gradle,
            commands::open_gradle_directory,
            commands::scan_maven_stale_files,
            commands::clean_maven_stale_files,
            commands::list_gradle_cache_dirs,
            commands::clean_gradle_cache_dir,
            commands::check_for_updates,
            commands::cancel_update_check,
            commands::open_external_url,
            commands::list_jvm_processes,
            commands::terminate_jvm_process,
            commands::capture_thread_dump,
            commands::save_thread_dump,
            commands::export_snapshot,
            commands::preview_snapshot,
            commands::apply_snapshot,
            commands::terminal_status,
            commands::install_cmd_autorun,
            commands::remove_cmd_autorun,
            commands::install_powershell_profile,
            commands::remove_powershell_profile,
            commands::install_unix_profile,
            commands::remove_unix_profile,
            commands::open_java_terminal,
            commands::scan_jdks,
            commands::import_jdk,
            commands::activate_jdk,
            commands::save_settings,
            commands::setup_environment,
            commands::update_jdk_meta,
            commands::remove_jdk,
            commands::choose_directory,
            commands::open_jdk_directory,
            commands::verify_java,
            commands::quit_app,
            commands::search_packages,
            commands::doctor_report,
            commands::doctor_fix,
            commands::open_data_dir,
            commands::list_backups,
            commands::preview_prune_backups,
            commands::prune_backups,
            commands::test_proxy,
            commands::bench_mirrors,
            commands::restore_environment,
            jobs::download_jobs,
            jobs::start_download,
            jobs::cancel_download
        ])
        .build(tauri::generate_context!())
        .expect("JDeck failed to start")
        .run(|app, event| {
            use tauri::Manager;
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                if app
                    .try_state::<jobs::Runtime>()
                    .is_some_and(|runtime| runtime.active())
                {
                    api.prevent_exit();
                    jobs::request_exit(app);
                }
            }
        });
}
