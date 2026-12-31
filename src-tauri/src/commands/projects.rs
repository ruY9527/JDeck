use super::{blocking, notify};
use jdeck_core::{
    config::ConfigStore,
    model::Config,
    projects::{ProjectInspection, ProjectListItem},
};
use tauri::Manager;

#[tauri::command]
pub async fn list_projects(
    store: tauri::State<'_, ConfigStore>,
) -> Result<Vec<ProjectListItem>, String> {
    let store = store.inner().clone();
    blocking(move || jdeck_core::projects::list_projects(&store)).await
}

#[tauri::command]
pub async fn inspect_project(path: std::path::PathBuf) -> Result<ProjectInspection, String> {
    blocking(move || jdeck_core::projects::inspect_project(path)).await
}

#[tauri::command]
pub async fn bind_project(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
    jdk_id: String,
    write_version_file: Option<bool>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::projects::bind_project(
            &store,
            path,
            &jdk_id,
            write_version_file.unwrap_or(false),
        )
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn bind_project_maven(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
    maven_id: Option<String>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::projects::bind_project_maven(&store, path, maven_id.as_deref())
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn bind_project_gradle(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
    gradle_id: Option<String>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::projects::bind_project_gradle(&store, path, gradle_id.as_deref())
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn bind_project_tag(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
    tag: Option<String>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config =
        blocking(move || jdeck_core::projects::bind_project_tag(&store, path, tag.as_deref()))
            .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn unbind_project(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
    remove_version_file: Option<bool>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::projects::unbind_project(&store, path, remove_version_file.unwrap_or(false))
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn write_project_jdeck_json(
    path: std::path::PathBuf,
    java_version: Option<String>,
    maven_version: Option<String>,
    gradle_version: Option<String>,
    force: Option<bool>,
) -> Result<String, String> {
    blocking(move || {
        let written = jdeck_core::projects::write_jdeck_json(
            &path,
            java_version.as_deref(),
            maven_version.as_deref(),
            gradle_version.as_deref(),
            force.unwrap_or(false),
        )?;
        Ok(written.to_string_lossy().into_owned())
    })
    .await
}
