use crate::docker::{get_docker_events, DockerEvent};
use crate::utils::Result;

#[tauri::command]
pub async fn get_docker_events_cmd(since_seconds: Option<i64>) -> Result<Vec<DockerEvent>> {
    get_docker_events(since_seconds).await
}
