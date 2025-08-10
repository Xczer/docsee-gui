use crate::utils::{DockerError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::process::Command as TokioCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposeProject {
    pub name: String,
    pub status: String,
    pub config_files: Vec<String>,
    pub services_count: i32,
}

#[derive(Debug, Deserialize)]
struct ComposeListEntry {
    #[serde(alias = "Name")]
    name: String,
    #[serde(alias = "Status")]
    status: Option<String>,
    #[serde(alias = "ConfigFiles", alias = "configFiles")]
    config_files: Option<String>,
}

pub async fn list_compose_projects() -> Result<Vec<ComposeProject>> {
    let output = TokioCommand::new("docker")
        .args(["compose", "ls", "--format", "json"])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to run docker compose: {e}"),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        // agar compose plugin hi installed nahi hai to error mat do, khali list bhej do
        if stderr.contains("not a docker command")
            || stderr.contains("is not a docker command")
            || stderr.contains("not found")
        {
            return Ok(vec![]);
        }
        return Err(DockerError::OperationFailed {
            message: format!("docker compose ls failed: {stderr}"),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let trimmed = stdout.trim();

    if trimmed.is_empty() {
        return Ok(vec![]);
    }

    let entries: Vec<ComposeListEntry> =
        serde_json::from_str(trimmed).map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to parse compose output: {e}"),
        })?;

    let projects = entries
        .into_iter()
        .map(|entry| {
            let config_files = entry
                .config_files
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<String>>();

            let services_count = config_files.len() as i32;

            ComposeProject {
                name: entry.name,
                status: entry.status.unwrap_or_default(),
                config_files,
                services_count,
            }
        })
        .collect();

    Ok(projects)
}

pub async fn compose_up(
    project_name: &str,
    env_overrides: Option<HashMap<String, String>>,
    profiles: Option<Vec<String>>,
) -> Result<String> {
    let mut cmd = TokioCommand::new("docker");
    cmd.args(["compose", "-p", project_name]);
    for profile in profiles.unwrap_or_default() {
        cmd.args(["--profile", &profile]);
    }
    cmd.args(["up", "-d"]);

    if let Some(ref envs) = env_overrides {
        cmd.envs(envs);
    }

    let output = cmd
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to run docker compose up: {e}"),
        })?;

    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    if !output.status.success() {
        return Err(DockerError::OperationFailed {
            message: format!("docker compose up failed: {combined}"),
        });
    }

    Ok(combined)
}

pub async fn compose_down(project_name: &str, remove_volumes: bool) -> Result<String> {
    let mut args = vec!["compose", "-p", project_name, "down"];
    if remove_volumes {
        args.push("-v");
    }

    let output = TokioCommand::new("docker")
        .args(&args)
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to run docker compose down: {e}"),
        })?;

    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    if !output.status.success() {
        return Err(DockerError::OperationFailed {
            message: format!("docker compose down failed: {combined}"),
        });
    }

    Ok(combined)
}

pub async fn compose_restart(project_name: &str) -> Result<String> {
    let output = TokioCommand::new("docker")
        .args(["compose", "-p", project_name, "restart"])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to run docker compose restart: {e}"),
        })?;

    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    if !output.status.success() {
        return Err(DockerError::OperationFailed {
            message: format!("docker compose restart failed: {combined}"),
        });
    }

    Ok(combined)
}
