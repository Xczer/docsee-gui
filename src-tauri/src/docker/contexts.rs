use crate::utils::{DockerError, Result};
use serde::{Deserialize, Serialize};
use tokio::process::Command as TokioCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerContext {
    pub name: String,
    pub description: String,
    pub docker_endpoint: String,
    pub current: bool,
}

#[derive(Debug, Deserialize)]
struct ContextListEntry {
    #[serde(alias = "Name")]
    name: Option<String>,
    #[serde(alias = "Description")]
    description: Option<String>,
    #[serde(alias = "DockerEndpoint")]
    docker_endpoint: Option<String>,
    #[serde(alias = "Current")]
    current: Option<bool>,
}

pub async fn list_contexts() -> Result<Vec<DockerContext>> {
    let output = TokioCommand::new("docker")
        .args(["context", "ls", "--format", "json"])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to list contexts: {e}"),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(DockerError::OperationFailed {
            message: format!("Context list failed: {stderr}"),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut contexts = Vec::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(entry) = serde_json::from_str::<ContextListEntry>(trimmed) {
            contexts.push(DockerContext {
                name: entry.name.unwrap_or_default(),
                description: entry.description.unwrap_or_default(),
                docker_endpoint: entry.docker_endpoint.unwrap_or_default(),
                current: entry.current.unwrap_or(false),
            });
        }
    }

    Ok(contexts)
}

pub async fn switch_context(name: &str) -> Result<String> {
    let output = TokioCommand::new("docker")
        .args(["context", "use", name])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to switch context: {e}"),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(DockerError::OperationFailed {
            message: format!("Context switch failed: {stderr}"),
        });
    }

    Ok(format!("Switched to context '{name}'"))
}
