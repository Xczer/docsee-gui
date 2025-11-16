use crate::docker::contexts;
use crate::docker::DOCKER_CLIENT;
use crate::utils::{DockerError, Result};
use bollard::Docker;
use tracing::info;

#[tauri::command]
pub async fn list_contexts_cmd() -> Result<Vec<contexts::DockerContext>> {
    contexts::list_contexts().await
}

#[tauri::command]
pub async fn switch_context_cmd(name: String) -> Result<String> {
    let result = contexts::switch_context(&name).await?;
    // context badal gaya, purana client ab galat daemon pe point karta hai so reconnect
    DOCKER_CLIENT.connect().await?;
    Ok(result)
}

#[tauri::command]
pub async fn connect_docker_with_host(host: String) -> Result<bool> {
    info!("Connecting to Docker with custom host: {}", host);

    let docker = if host.starts_with("unix://") {
        let path = host.trim_start_matches("unix://");
        Docker::connect_with_socket(path, 120, bollard::API_DEFAULT_VERSION).map_err(|e| {
            DockerError::OperationFailed {
                message: format!("Failed to connect via socket: {e}"),
            }
        })?
    } else if host.starts_with("tcp://") || host.starts_with("http://") {
        Docker::connect_with_http(&host, 120, bollard::API_DEFAULT_VERSION).map_err(|e| {
            DockerError::OperationFailed {
                message: format!("Failed to connect via HTTP: {e}"),
            }
        })?
    } else {
        Docker::connect_with_local_defaults().map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to connect with defaults: {e}"),
        })?
    };

    // ping via version() to make sure the host is actually reachable
    docker
        .version()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Connection test failed: {e}"),
        })?;

    Ok(true)
}
