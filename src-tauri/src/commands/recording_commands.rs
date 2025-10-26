use crate::docker::pty::{
    delete_recording, get_recording, list_recordings, start_recording, stop_recording,
    RecordingEntry, RecordingInfo,
};
use crate::utils::Result;

#[tauri::command]
pub async fn start_recording_cmd(session_id: String) -> Result<()> {
    start_recording(&session_id).await
}

#[tauri::command]
pub async fn stop_recording_cmd(
    session_id: String,
    container_name: String,
) -> Result<RecordingInfo> {
    stop_recording(&session_id, &container_name).await
}

#[tauri::command]
pub async fn list_recordings_cmd() -> Result<Vec<RecordingInfo>> {
    list_recordings().await
}

#[tauri::command]
pub async fn get_recording_cmd(id: String) -> Result<Vec<RecordingEntry>> {
    get_recording(&id).await
}

#[tauri::command]
pub async fn delete_recording_cmd(id: String) -> Result<()> {
    delete_recording(&id).await
}
