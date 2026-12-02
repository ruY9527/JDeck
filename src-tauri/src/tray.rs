use jdeck_core::{config::ConfigStore, model::Config};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};

fn menu(app: &tauri::AppHandle, config: &Config) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    let active = config
        .jdks
        .iter()
        .find(|jdk| Some(&jdk.id) == config.global_jdk_id.as_ref());
    let title = active
        .map(|jdk| format!("Java {} · {}", jdk.version, jdk.vendor))
        .unwrap_or_else(|| "尚未选择 Java 环境".into());
    menu.append(&MenuItem::with_id(
        app,
        "status",
        title,
        false,
        None::<&str>,
    )?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    for jdk in &config.jdks {
        menu.append(&CheckMenuItem::with_id(
            app,
            format!("jdk:{}", jdk.id),
            &jdk.name,
            true,
            Some(&jdk.id) == config.global_jdk_id.as_ref(),
            None::<&str>,
        )?)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    for (id, title) in [
        ("main", "打开 JDeck"),
        ("settings", "设置"),
        ("quit", "退出"),
    ] {
        menu.append(&MenuItem::with_id(app, id, title, true, None::<&str>)?)?;
    }
    Ok(menu)
}

fn show(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn create(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let config = app.state::<ConfigStore>().load()?;
    let icon = app
        .default_window_icon()
        .ok_or("Application icon is missing")?
        .clone();
    TrayIconBuilder::with_id("jdeck-tray")
        .icon(icon)
        .tooltip("JDeck · Java 环境控制台")
        .menu(&menu(app.handle(), &config)?)
        .show_menu_on_left_click(true)
        .on_tray_icon_event(|tray, event| {
            if matches!(event, TrayIconEvent::DoubleClick { .. }) {
                show(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "quit" => crate::jobs::request_exit(app),
            "main" => show(app),
            "settings" => {
                show(app);
                let _ = app.emit("navigate", "settings");
            }
            id => {
                if let Some(id) = id.strip_prefix("jdk:") {
                    let app = app.clone();
                    let id = id.to_owned();
                    tauri::async_runtime::spawn_blocking(move || {
                        if let Err(error) = crate::commands::activate(&app, &id) {
                            show(&app);
                            let _ = app.emit("operation-error", error);
                        }
                    });
                }
            }
        })
        .build(app)?;
    Ok(())
}

pub fn refresh(app: &tauri::AppHandle, config: &Config) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id("jdeck-tray") {
        tray.set_menu(Some(menu(app, config)?))?;
    }
    Ok(())
}
