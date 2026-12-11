use jdeck_core::{
    config::ConfigStore,
    model::{Config, Language, ResolvedLanguage},
    platform,
};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};

/// Every native tray string in one place, so a language can never be half applied.
struct TrayText {
    no_jdk: &'static str,
    open: &'static str,
    settings: &'static str,
    quit: &'static str,
    tooltip: &'static str,
}

fn text(language: Language) -> TrayText {
    match language.resolved(platform::detect_system_locale().as_deref()) {
        ResolvedLanguage::ZhCn => TrayText {
            no_jdk: "尚未选择 Java 环境",
            open: "打开 JDeck",
            settings: "设置",
            quit: "退出",
            tooltip: "JDeck · Java 环境控制台",
        },
        ResolvedLanguage::EnUs => TrayText {
            no_jdk: "No JDK selected",
            open: "Open JDeck",
            settings: "Settings",
            quit: "Quit",
            tooltip: "JDeck · Java Environment Control Deck",
        },
    }
}

fn menu(app: &tauri::AppHandle, config: &Config) -> tauri::Result<Menu<tauri::Wry>> {
    let strings = text(config.language);
    let menu = Menu::new(app)?;
    let active = config
        .jdks
        .iter()
        .find(|jdk| Some(&jdk.id) == config.global_jdk_id.as_ref());
    let title = active
        .map(|jdk| format!("Java {} · {}", jdk.version, jdk.vendor))
        .unwrap_or_else(|| strings.no_jdk.to_string());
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
        ("main", strings.open),
        ("settings", strings.settings),
        ("quit", strings.quit),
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
        .tooltip(text(config.language).tooltip)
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
        tray.set_tooltip(Some(text(config.language).tooltip))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_languages_select_matching_native_strings() {
        let chinese = text(Language::ZhCn);
        assert_eq!(chinese.no_jdk, "尚未选择 Java 环境");
        assert_eq!(chinese.open, "打开 JDeck");
        assert_eq!(chinese.settings, "设置");
        assert_eq!(chinese.quit, "退出");
        assert_eq!(chinese.tooltip, "JDeck · Java 环境控制台");

        let english = text(Language::EnUs);
        assert_eq!(english.no_jdk, "No JDK selected");
        assert_eq!(english.open, "Open JDeck");
        assert_eq!(english.settings, "Settings");
        assert_eq!(english.quit, "Quit");
        assert_eq!(english.tooltip, "JDeck · Java Environment Control Deck");
    }

    #[test]
    fn system_language_always_resolves_to_one_of_the_two_locales() {
        let resolved = text(Language::System);
        assert!(matches!(
            resolved.no_jdk,
            "尚未选择 Java 环境" | "No JDK selected"
        ));
        assert!(matches!(
            resolved.tooltip,
            "JDeck · Java 环境控制台" | "JDeck · Java Environment Control Deck"
        ));
    }
}
