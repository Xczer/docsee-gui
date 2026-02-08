use crate::docker::auto_update::{
    auto_update_container, check_image_update, AutoUpdateResult, ImageUpdateStatus,
};
use crate::utils::Result;

#[tauri::command]
pub async fn check_image_update_cmd(image_ref: String) -> Result<ImageUpdateStatus> {
    check_image_update(&image_ref).await
}

#[tauri::command]
pub async fn auto_update_container_cmd(container_id: String) -> Result<AutoUpdateResult> {
    auto_update_container(&container_id).await
}
