use crate::docker::streaming::STREAM_MANAGER;
use crate::utils::{log_docker_operation, DockerError, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::SystemTime;
use tauri::Emitter;
use tokio::process::Command as TokioCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposeWatchEvent {
    pub project_name: String,
    pub file_path: String,
    pub event_type: String, // "modified", "created", "deleted"
    pub timestamp: u64,
}

/// polls the file mtime every 2s (no inotify, keeps it simple/portable) and fires a
/// compose-file-changed event. auto_restart bhi ho to compose up -d chala deta hai.
pub async fn start_compose_watch(
    app: tauri::AppHandle,
    project_name: &str,
    file_path: &str,
    auto_restart: bool,
) -> Result<()> {
    let key = format!("compose-watch-{}", project_name);
    let project = project_name.to_string();
    let path = file_path.to_string();
    let path_buf = PathBuf::from(file_path);

    if !path_buf.exists() {
        return Err(DockerError::OperationFailed {
            message: format!("Compose file not found: {}", file_path),
        });
    }

    // baseline mtime we compare against
    let initial_mtime = std::fs::metadata(&path_buf)
        .and_then(|m| m.modified())
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to read file metadata: {e}"),
        })?;

    log_docker_operation(
        "start_compose_watch",
        true,
        Some(&format!(
            "Started watching compose file for project '{project}': {path}"
        )),
    );

    let handle = tokio::spawn(async move {
        let mut last_mtime = initial_mtime;

        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

            let current_mtime = match std::fs::metadata(&path_buf).and_then(|m| m.modified()) {
                Ok(t) => t,
                Err(_) => {
                    // metadata fail = file shayad delete ho gayi, ek delete event bhej do
                    let now = SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();

                    let event = ComposeWatchEvent {
                        project_name: project.clone(),
                        file_path: path.clone(),
                        event_type: "deleted".to_string(),
                        timestamp: now,
                    };
                    let _ = app.emit("compose-file-changed", &event);
                    // keep polling, file might come back
                    continue;
                }
            };

            if current_mtime != last_mtime {
                last_mtime = current_mtime;

                let now = SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();

                let event = ComposeWatchEvent {
                    project_name: project.clone(),
                    file_path: path.clone(),
                    event_type: "modified".to_string(),
                    timestamp: now,
                };

                let _ = app.emit("compose-file-changed", &event);

                log_docker_operation(
                    "compose_watch",
                    true,
                    Some(&format!(
                        "Compose file changed for project '{}': {}",
                        project, path
                    )),
                );

                if auto_restart {
                    log_docker_operation(
                        "compose_watch",
                        true,
                        Some(&format!("Auto-restarting compose project '{}'", project)),
                    );

                    let result = TokioCommand::new("docker")
                        .args(["compose", "-f", &path, "-p", &project, "up", "-d"])
                        .output()
                        .await;

                    match result {
                        Ok(output) => {
                            if output.status.success() {
                                log_docker_operation(
                                    "compose_watch",
                                    true,
                                    Some(&format!(
                                        "Auto-restart successful for project '{}'",
                                        project
                                    )),
                                );

                                let restart_event = ComposeWatchEvent {
                                    project_name: project.clone(),
                                    file_path: path.clone(),
                                    event_type: "restarted".to_string(),
                                    timestamp: now,
                                };
                                let _ = app.emit("compose-file-changed", &restart_event);
                            } else {
                                let stderr = String::from_utf8_lossy(&output.stderr);
                                log_docker_operation(
                                    "compose_watch",
                                    false,
                                    Some(&format!(
                                        "Auto-restart failed for '{}': {}",
                                        project, stderr
                                    )),
                                );
                            }
                        }
                        Err(e) => {
                            log_docker_operation(
                                "compose_watch",
                                false,
                                Some(&format!("Auto-restart error for '{}': {}", project, e)),
                            );
                        }
                    }
                }
            }
        }
    });

    STREAM_MANAGER.start_stream(key, handle).await;
    Ok(())
}

pub async fn stop_compose_watch(project_name: &str) -> Result<()> {
    let key = format!("compose-watch-{}", project_name);
    let stopped = STREAM_MANAGER.stop_stream(&key).await;

    if stopped {
        log_docker_operation(
            "stop_compose_watch",
            true,
            Some(&format!(
                "Stopped watching compose file for project '{project_name}'"
            )),
        );
    }

    Ok(())
}
