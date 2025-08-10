use crate::docker::compose::{
    compose_down, compose_restart, compose_up, list_compose_projects, ComposeProject,
};
use crate::utils::Result;
use std::collections::HashMap;

#[tauri::command]
pub async fn list_compose_projects_cmd() -> Result<Vec<ComposeProject>> {
    list_compose_projects().await
}

#[tauri::command]
pub async fn compose_up_cmd(
    project_name: String,
    env_overrides: Option<HashMap<String, String>>,
    profiles: Option<Vec<String>>,
) -> Result<String> {
    compose_up(&project_name, env_overrides, profiles).await
}

#[tauri::command]
pub async fn compose_down_cmd(project_name: String, remove_volumes: bool) -> Result<String> {
    compose_down(&project_name, remove_volumes).await
}

#[tauri::command]
pub async fn compose_restart_cmd(project_name: String) -> Result<String> {
    compose_restart(&project_name).await
}
