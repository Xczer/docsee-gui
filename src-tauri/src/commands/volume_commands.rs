use crate::docker::DOCKER_CLIENT;
use crate::utils::{DockerError, Result};
use bollard::volume::{ListVolumesOptions, RemoveVolumeOptions};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::command;
use tokio::process::Command as TokioCommand;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DockerVolume {
    pub name: String,
    pub driver: String,
    pub mountpoint: String,
    pub created_at: Option<String>,
    pub scope: String,
    pub status: Option<HashMap<String, String>>,
    pub labels: Option<HashMap<String, String>>,
    pub options: Option<HashMap<String, String>>,
    pub usage_data: Option<VolumeUsageData>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VolumeUsageData {
    pub size: Option<i64>,
    pub ref_count: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VolumePruneResponse {
    pub volumes_deleted: Option<Vec<String>>,
    pub space_reclaimed: Option<u64>,
}

#[command]
pub async fn get_volumes() -> Result<Vec<DockerVolume>> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(ListVolumesOptions::<String> {
        ..Default::default()
    });

    let volumes_response =
        client
            .list_volumes(options)
            .await
            .map_err(|e| DockerError::OperationFailed {
                message: format!("Failed to list volumes: {e}"),
            })?;

    let mut result = Vec::new();

    if let Some(volumes) = volumes_response.volumes {
        for volume in volumes {
            let usage_data = volume.usage_data.map(|data| VolumeUsageData {
                size: Some(data.size),
                ref_count: Some(data.ref_count),
            });

            result.push(DockerVolume {
                name: volume.name,
                driver: volume.driver,
                mountpoint: volume.mountpoint,
                created_at: volume.created_at,
                scope: volume.scope.map(|s| s.to_string()).unwrap_or_default(),
                status: volume
                    .status
                    .map(|s| s.into_keys().map(|k| (k, String::new())).collect()),
                labels: Some(volume.labels),
                options: Some(volume.options),
                usage_data,
            });
        }
    }

    Ok(result)
}

#[command]
pub async fn get_volume_details(name: String) -> Result<DockerVolume> {
    let client = DOCKER_CLIENT.get_client().await?;

    let volume = client
        .inspect_volume(&name)
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to inspect volume: {e}"),
        })?;

    let usage_data = volume.usage_data.map(|data| VolumeUsageData {
        size: Some(data.size),
        ref_count: Some(data.ref_count),
    });

    Ok(DockerVolume {
        name: volume.name,
        driver: volume.driver,
        mountpoint: volume.mountpoint,
        created_at: volume.created_at,
        scope: volume.scope.map(|s| s.to_string()).unwrap_or_default(),
        status: volume
            .status
            .map(|s| s.into_keys().map(|k| (k, String::new())).collect()),
        labels: Some(volume.labels),
        options: Some(volume.options),
        usage_data,
    })
}

#[command]
pub async fn remove_volume_cmd(name: String, force: Option<bool>) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = RemoveVolumeOptions {
        force: force.unwrap_or(false),
    };

    client
        .remove_volume(&name, Some(options))
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to remove volume: {e}"),
        })?;

    Ok(())
}

#[command]
pub async fn prune_volumes_cmd() -> Result<VolumePruneResponse> {
    let client = DOCKER_CLIENT.get_client().await?;

    let response = client
        .prune_volumes(None::<bollard::volume::PruneVolumesOptions<String>>)
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to prune volumes: {e}"),
        })?;

    Ok(VolumePruneResponse {
        volumes_deleted: response.volumes_deleted,
        space_reclaimed: response.space_reclaimed.map(|v| v as u64),
    })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateVolumeRequest {
    pub name: String,
    pub driver: Option<String>,
    pub labels: Option<HashMap<String, String>>,
}

#[command]
pub async fn create_volume_cmd(options: CreateVolumeRequest) -> Result<DockerVolume> {
    let client = DOCKER_CLIENT.get_client().await?;

    use bollard::volume::CreateVolumeOptions;

    let create_options = CreateVolumeOptions {
        name: options.name,
        driver: options.driver.unwrap_or_else(|| "local".to_string()),
        labels: options.labels.unwrap_or_default(),
        ..Default::default()
    };

    let volume =
        client
            .create_volume(create_options)
            .await
            .map_err(|e| DockerError::OperationFailed {
                message: format!("Failed to create volume: {e}"),
            })?;

    let usage_data = volume.usage_data.map(|data| VolumeUsageData {
        size: Some(data.size),
        ref_count: Some(data.ref_count),
    });

    Ok(DockerVolume {
        name: volume.name,
        driver: volume.driver,
        mountpoint: volume.mountpoint,
        created_at: volume.created_at,
        scope: volume.scope.map(|s| s.to_string()).unwrap_or_default(),
        status: volume
            .status
            .map(|s| s.into_keys().map(|k| (k, String::new())).collect()),
        labels: Some(volume.labels),
        options: Some(volume.options),
        usage_data,
    })
}

// volume browsing stuff below

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VolumeFileEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: String,
    pub modified: String,
    pub permissions: String,
}

fn parse_ls_line(line: &str) -> Option<VolumeFileEntry> {
    let line = line.trim();
    if line.is_empty() || line.starts_with("total") {
        return None;
    }
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.len() < 9 {
        return None;
    }
    let permissions = tokens[0].to_string();
    let is_dir = permissions.starts_with('d');
    let size = tokens[4].to_string();
    let modified = format!("{} {} {}", tokens[5], tokens[6], tokens[7]);
    let name = tokens[8..].join(" ");
    if name == "." || name == ".." {
        return None;
    }
    let name = if permissions.starts_with('l') {
        if let Some(pos) = name.find(" -> ") {
            name[..pos].to_string()
        } else {
            name
        }
    } else {
        name
    };
    Some(VolumeFileEntry {
        name,
        is_dir,
        size,
        modified,
        permissions,
    })
}

#[command]
pub async fn browse_volume_cmd(volume_name: String, path: String) -> Result<Vec<VolumeFileEntry>> {
    let safe_path = if path.is_empty() || path == "/" {
        String::new()
    } else {
        let p = path.replace("..", "");
        if p.starts_with('/') {
            p
        } else {
            format!("/{}", p)
        }
    };
    let vol_path = format!("/vol{}", safe_path);
    let output = TokioCommand::new("docker")
        .args([
            "run",
            "--rm",
            "-v",
            &format!("{}:/vol:ro", volume_name),
            "alpine",
            "ls",
            "-la",
            &vol_path,
        ])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to browse volume: {}", e),
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(DockerError::OperationFailed {
            message: format!("Failed to list volume contents: {}", stderr),
        });
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.lines().filter_map(parse_ls_line).collect())
}

#[command]
pub async fn read_volume_file_cmd(volume_name: String, file_path: String) -> Result<String> {
    let safe_path = file_path.replace("..", "");
    let vol_path = if safe_path.starts_with('/') {
        format!("/vol{}", safe_path)
    } else {
        format!("/vol/{}", safe_path)
    };
    let output = TokioCommand::new("docker")
        .args([
            "run",
            "--rm",
            "-v",
            &format!("{}:/vol:ro", volume_name),
            "alpine",
            "sh",
            "-c",
            &format!("head -c 1048576 '{}'", vol_path),
        ])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to read volume file: {}", e),
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(DockerError::OperationFailed {
            message: format!("Failed to read file: {}", stderr),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
