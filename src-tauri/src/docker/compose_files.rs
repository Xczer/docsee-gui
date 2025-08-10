use crate::utils::{DockerError, Result};
use tokio::process::Command as TokioCommand;

pub async fn read_compose_file(path: &str) -> Result<String> {
    tokio::fs::read_to_string(path)
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to read compose file: {e}"),
        })
}

pub async fn write_compose_file(path: &str, content: &str) -> Result<String> {
    tokio::fs::write(path, content)
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to write compose file: {e}"),
        })?;
    Ok(format!("Compose file saved to {path}"))
}

pub async fn validate_compose_file(path: &str) -> Result<String> {
    let output = TokioCommand::new("docker")
        .args(["compose", "-f", path, "config"])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to validate compose file: {e}"),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(DockerError::OperationFailed {
            message: format!("Compose validation failed: {stderr}"),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.to_string())
}
