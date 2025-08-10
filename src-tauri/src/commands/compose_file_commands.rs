use crate::docker::compose_files;
use crate::utils::Result;

#[tauri::command]
pub async fn read_compose_file_cmd(path: String) -> Result<String> {
    compose_files::read_compose_file(&path).await
}

#[tauri::command]
pub async fn write_compose_file_cmd(path: String, content: String) -> Result<String> {
    compose_files::write_compose_file(&path, &content).await
}

#[tauri::command]
pub async fn validate_compose_file_cmd(path: String) -> Result<String> {
    compose_files::validate_compose_file(&path).await
}
