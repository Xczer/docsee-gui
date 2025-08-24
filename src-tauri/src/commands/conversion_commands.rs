use crate::docker::client::DOCKER_CLIENT;
use crate::docker::run_to_compose::{container_to_compose, ComposeConversionResult};
use crate::utils::{log_docker_operation, DockerError, Result};
use bollard::container::InspectContainerOptions;

#[tauri::command]
pub async fn container_to_compose_cmd(container_id: String) -> Result<ComposeConversionResult> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(InspectContainerOptions { size: false });

    match client.inspect_container(&container_id, options).await {
        Ok(inspect_response) => {
            // easier to walk the inspect data as generic json than the bollard structs
            let inspect_json = serde_json::to_value(&inspect_response).map_err(|e| {
                log_docker_operation(
                    "container_to_compose",
                    false,
                    Some(&format!("Serialization error: {}", e)),
                );
                DockerError::Serialization(e)
            })?;

            let result = container_to_compose(inspect_json)?;

            log_docker_operation(
                "container_to_compose",
                true,
                Some(&format!(
                    "Converted container {} to compose ({} warnings)",
                    container_id,
                    result.warnings.len()
                )),
            );

            Ok(result)
        }
        Err(e) => {
            log_docker_operation(
                "container_to_compose",
                false,
                Some(&format!("Failed to inspect container: {}", e)),
            );
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: container_id })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}
