use crate::utils::{DockerError, Result};
use std::path::Path;
use tokio::process::Command as TokioCommand;

pub async fn export_volume(volume_name: &str, output_path: &str) -> Result<String> {
    let path = Path::new(output_path);
    let parent_dir = path
        .parent()
        .ok_or_else(|| DockerError::OperationFailed {
            message: "Invalid output path".to_string(),
        })?
        .to_string_lossy()
        .to_string();
    let filename = path
        .file_name()
        .ok_or_else(|| DockerError::OperationFailed {
            message: "Invalid output filename".to_string(),
        })?
        .to_string_lossy()
        .to_string();

    let volume_mount = format!("{volume_name}:/data");
    let backup_mount = format!("{parent_dir}:/backup");
    let tar_path = format!("/backup/{filename}");

    let output = TokioCommand::new("docker")
        .args([
            "run",
            "--rm",
            "-v",
            &volume_mount,
            "-v",
            &backup_mount,
            "alpine",
            "tar",
            "czf",
            &tar_path,
            "-C",
            "/data",
            ".",
        ])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to export volume: {e}"),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(DockerError::OperationFailed {
            message: format!("Volume export failed: {stderr}"),
        });
    }

    Ok(format!("Volume '{volume_name}' exported to {output_path}"))
}

pub async fn import_volume(volume_name: &str, input_path: &str) -> Result<String> {
    let path = Path::new(input_path);
    let parent_dir = path
        .parent()
        .ok_or_else(|| DockerError::OperationFailed {
            message: "Invalid input path".to_string(),
        })?
        .to_string_lossy()
        .to_string();
    let filename = path
        .file_name()
        .ok_or_else(|| DockerError::OperationFailed {
            message: "Invalid input filename".to_string(),
        })?
        .to_string_lossy()
        .to_string();

    let volume_mount = format!("{volume_name}:/data");
    let backup_mount = format!("{parent_dir}:/backup:ro");
    let tar_path = format!("/backup/{filename}");

    let output = TokioCommand::new("docker")
        .args([
            "run",
            "--rm",
            "-v",
            &volume_mount,
            "-v",
            &backup_mount,
            "alpine",
            "tar",
            "xzf",
            &tar_path,
            "-C",
            "/data",
        ])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to import volume: {e}"),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(DockerError::OperationFailed {
            message: format!("Volume import failed: {stderr}"),
        });
    }

    Ok(format!("Volume '{volume_name}' imported from {input_path}"))
}
