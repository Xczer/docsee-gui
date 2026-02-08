use crate::docker::client::DOCKER_CLIENT;
use crate::utils::{log_docker_operation, DockerError, Result};
use bollard::container::{
    Config, CreateContainerOptions, InspectContainerOptions, StartContainerOptions,
    StopContainerOptions,
};
use bollard::image::CreateImageOptions;
use futures_util::stream::TryStreamExt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageUpdateStatus {
    pub update_available: bool,
    pub current_digest: String,
    pub latest_digest: String,
    pub image_ref: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoUpdateResult {
    pub success: bool,
    pub old_image_id: String,
    pub new_image_id: String,
    pub new_container_id: String,
    pub message: String,
}

/// pulls the image and compares digest before/after to know if registry has something newer
pub async fn check_image_update(image_ref: &str) -> Result<ImageUpdateStatus> {
    let client = DOCKER_CLIENT.get_client().await?;

    // digest jo abhi locally hai
    let current_digest = match client.inspect_image(image_ref).await {
        Ok(inspect) => inspect
            .repo_digests
            .unwrap_or_default()
            .first()
            .cloned()
            .unwrap_or_default(),
        Err(e) => {
            log_docker_operation("check_image_update", false, Some(&e.to_string()));
            return Err(DockerError::Connection(e));
        }
    };

    let options = Some(CreateImageOptions {
        from_image: image_ref.to_string(),
        ..Default::default()
    });

    if let Err(e) = client
        .create_image(options, None, None)
        .try_collect::<Vec<_>>()
        .await
    {
        log_docker_operation("check_image_update", false, Some(&e.to_string()));
        return Err(DockerError::Connection(e));
    }

    // pull ke baad dobara inspect, ab naya digest milega
    let latest_digest = match client.inspect_image(image_ref).await {
        Ok(inspect) => inspect
            .repo_digests
            .unwrap_or_default()
            .first()
            .cloned()
            .unwrap_or_default(),
        Err(e) => {
            log_docker_operation("check_image_update", false, Some(&e.to_string()));
            return Err(DockerError::Connection(e));
        }
    };

    let update_available =
        !current_digest.is_empty() && !latest_digest.is_empty() && current_digest != latest_digest;

    log_docker_operation(
        "check_image_update",
        true,
        Some(&format!(
            "Checked {image_ref}: update_available={update_available}"
        )),
    );

    Ok(ImageUpdateStatus {
        update_available,
        current_digest,
        latest_digest,
        image_ref: image_ref.to_string(),
    })
}

/// grabs the old container's config, pulls new image, kills+recreates with same config on the new image.
/// basically watchtower-style update, container id changes after this.
pub async fn auto_update_container(container_id: &str) -> Result<AutoUpdateResult> {
    let client = DOCKER_CLIENT.get_client().await?;

    // need the full config so we can rebuild the exact same container later
    let inspect = client
        .inspect_container(container_id, Some(InspectContainerOptions { size: false }))
        .await
        .map_err(|e| {
            log_docker_operation("auto_update_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                DockerError::ContainerNotFound {
                    id: container_id.to_string(),
                }
            } else {
                DockerError::Connection(e)
            }
        })?;

    let old_image_id = inspect.image.clone().unwrap_or_default();
    let container_name = inspect
        .name
        .clone()
        .unwrap_or_default()
        .trim_start_matches('/')
        .to_string();

    // prefer config.image (the tag) over image id, warna new pull match nahi karega
    let image_ref = inspect
        .config
        .as_ref()
        .and_then(|c| c.image.clone())
        .unwrap_or_else(|| old_image_id.clone());

    let pull_options = Some(CreateImageOptions {
        from_image: image_ref.clone(),
        ..Default::default()
    });

    client
        .create_image(pull_options, None, None)
        .try_collect::<Vec<_>>()
        .await
        .map_err(|e| {
            log_docker_operation("auto_update_container", false, Some(&e.to_string()));
            DockerError::Connection(e)
        })?;

    let new_image_inspect = client.inspect_image(&image_ref).await.map_err(|e| {
        log_docker_operation("auto_update_container", false, Some(&e.to_string()));
        DockerError::Connection(e)
    })?;
    let new_image_id = new_image_inspect.id.clone().unwrap_or_default();

    let stop_options = StopContainerOptions { t: 10 };
    // agar already stopped hai to error aayega, ignore kar do
    let _ = client
        .stop_container(container_id, Some(stop_options))
        .await;

    // old container hatao, warna naam clash karega
    client
        .remove_container(
            container_id,
            Some(bollard::container::RemoveContainerOptions {
                force: true,
                ..Default::default()
            }),
        )
        .await
        .map_err(|e| {
            log_docker_operation("auto_update_container", false, Some(&e.to_string()));
            DockerError::Connection(e)
        })?;

    // rebuild with same config but pointing at the new image
    let original_config = inspect.config.unwrap_or_default();
    let original_host_config = inspect.host_config;

    let new_config = Config {
        image: Some(image_ref.clone()),
        cmd: original_config.cmd,
        env: original_config.env,
        exposed_ports: original_config.exposed_ports,
        labels: original_config.labels,
        working_dir: original_config.working_dir,
        entrypoint: original_config.entrypoint,
        volumes: original_config.volumes,
        user: original_config.user,
        hostname: original_config.hostname,
        domainname: original_config.domainname,
        tty: original_config.tty,
        open_stdin: original_config.open_stdin,
        stdin_once: original_config.stdin_once,
        attach_stdin: original_config.attach_stdin,
        attach_stdout: original_config.attach_stdout,
        attach_stderr: original_config.attach_stderr,
        host_config: original_host_config,
        ..Default::default()
    };

    let create_options = if !container_name.is_empty() {
        Some(CreateContainerOptions {
            name: container_name.clone(),
            platform: None,
        })
    } else {
        None
    };

    let create_response = client
        .create_container(create_options, new_config)
        .await
        .map_err(|e| {
            log_docker_operation("auto_update_container", false, Some(&e.to_string()));
            DockerError::Connection(e)
        })?;

    let new_container_id = create_response.id.clone();

    client
        .start_container(&new_container_id, None::<StartContainerOptions<String>>)
        .await
        .map_err(|e| {
            log_docker_operation("auto_update_container", false, Some(&e.to_string()));
            DockerError::Connection(e)
        })?;

    log_docker_operation(
        "auto_update_container",
        true,
        Some(&format!(
            "Updated container {container_name}: {old_image_id} -> {new_image_id}"
        )),
    );

    Ok(AutoUpdateResult {
        success: true,
        old_image_id,
        new_image_id,
        new_container_id,
        message: format!(
            "Container '{}' updated successfully with new image",
            container_name
        ),
    })
}
