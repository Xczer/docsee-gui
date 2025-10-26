use crate::utils::Result;
use crate::webhook::{
    get_webhook_status, start_webhook_server, stop_webhook_server, WebhookConfig, WebhookStatus,
};

#[tauri::command]
pub async fn start_webhook_server_cmd(config: WebhookConfig) -> Result<WebhookStatus> {
    start_webhook_server(config).await
}

#[tauri::command]
pub async fn stop_webhook_server_cmd() -> Result<()> {
    stop_webhook_server().await
}

#[tauri::command]
pub async fn get_webhook_status_cmd() -> WebhookStatus {
    get_webhook_status().await
}
