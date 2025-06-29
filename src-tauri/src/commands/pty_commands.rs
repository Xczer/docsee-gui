use crate::docker::pty;

#[tauri::command]
pub async fn start_pty_session_cmd(
    app: tauri::AppHandle,
    container_id: String,
    shell: String,
) -> Result<String, String> {
    pty::start_pty_session(app, &container_id, &shell)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn write_pty_input_cmd(session_id: String, data: Vec<u8>) -> Result<(), String> {
    pty::write_pty_input(&session_id, data)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn resize_pty_cmd(session_id: String, cols: u16, rows: u16) -> Result<(), String> {
    pty::resize_pty(&session_id, cols, rows)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn stop_pty_session_cmd(session_id: String) -> Result<(), String> {
    pty::stop_pty_session(&session_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn attach_container_cmd(
    app: tauri::AppHandle,
    container_id: String,
) -> Result<String, String> {
    pty::attach_container(app, &container_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn detach_container_cmd(session_id: String) -> Result<(), String> {
    pty::detach_container(&session_id)
        .await
        .map_err(|e| e.to_string())
}
