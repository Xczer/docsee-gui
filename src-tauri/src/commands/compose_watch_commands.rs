use crate::docker::compose_watch;
use crate::utils::Result;

#[tauri::command]
pub async fn start_compose_watch_cmd(
    app: tauri::AppHandle,
    project_name: String,
    file_path: String,
    auto_restart: bool,
) -> Result<()> {
    compose_watch::start_compose_watch(app, &project_name, &file_path, auto_restart).await
}

#[tauri::command]
pub async fn stop_compose_watch_cmd(project_name: String) -> Result<()> {
    compose_watch::stop_compose_watch(&project_name).await
}
