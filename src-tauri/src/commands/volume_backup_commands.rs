use crate::docker::volume_backup;
use crate::utils::Result;

#[tauri::command]
pub async fn export_volume_cmd(volume_name: String, output_path: String) -> Result<String> {
    volume_backup::export_volume(&volume_name, &output_path).await
}

#[tauri::command]
pub async fn import_volume_cmd(volume_name: String, input_path: String) -> Result<String> {
    volume_backup::import_volume(&volume_name, &input_path).await
}
