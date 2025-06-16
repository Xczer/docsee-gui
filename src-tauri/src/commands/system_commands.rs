use crate::docker::{
    get_connection_status, get_docker_stats, get_docker_system_info, system_prune,
    DockerConnectionStatus, DockerStats, DockerSystemInfo, SystemPruneResult, DOCKER_CLIENT,
};
use crate::utils::{DockerError, Result};
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

#[tauri::command]
pub async fn connect_docker() -> Result<bool> {
    info!("Frontend requested Docker connection...");
    let result = DOCKER_CLIENT.connect().await;
    match &result {
        Ok(true) => info!("Docker connection command successful"),
        Ok(false) => warn!("Docker connection command returned false"),
        Err(e) => error!("Docker connection command failed: {}", e),
    }
    result
}

#[tauri::command]
pub async fn disconnect_docker() -> Result<()> {
    info!("Frontend requested Docker disconnection...");
    DOCKER_CLIENT.disconnect().await;
    Ok(())
}

#[tauri::command]
pub async fn get_docker_connection_status() -> DockerConnectionStatus {
    info!("Frontend requested connection status...");
    let status = get_connection_status().await;
    info!(
        "Connection status: connected={}, error={:?}",
        status.connected, status.error
    );
    status
}

#[tauri::command]
pub async fn get_system_info() -> Result<DockerSystemInfo> {
    info!("Frontend requested system info...");
    get_docker_system_info().await
}

#[tauri::command]
pub async fn get_system_stats() -> Result<DockerStats> {
    info!("Frontend requested system stats...");
    get_docker_stats().await
}

#[tauri::command]
pub async fn test_docker_connection() -> Result<bool> {
    info!("Frontend requested connection test...");
    let result = DOCKER_CLIENT.test_connection().await;
    match &result {
        Ok(true) => info!("Connection test successful"),
        Ok(false) => info!("Connection test failed - not connected"),
        Err(e) => error!("Connection test error: {}", e),
    }
    result
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SystemDfResponse {
    pub images_size: i64,
    pub containers_size: i64,
    pub volumes_size: i64,
    pub build_cache_size: i64,
    pub total_size: i64,
    pub images_count: i64,
    pub containers_count: i64,
    pub volumes_count: i64,
    pub build_cache_count: i64,
}

#[tauri::command]
pub async fn get_system_df_cmd() -> Result<SystemDfResponse> {
    info!("Frontend requested system disk usage...");
    let client = DOCKER_CLIENT.get_client().await?;

    let df = client
        .df()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to get system disk usage: {e}"),
        })?;

    let images_size: i64 = df
        .images
        .as_ref()
        .map(|imgs| imgs.iter().map(|img| img.size).sum())
        .unwrap_or(0);
    let images_count = df
        .images
        .as_ref()
        .map(|imgs| imgs.len() as i64)
        .unwrap_or(0);

    let containers_size: i64 = df
        .containers
        .as_ref()
        .map(|containers| containers.iter().map(|c| c.size_rw.unwrap_or(0)).sum())
        .unwrap_or(0);
    let containers_count = df.containers.as_ref().map(|c| c.len() as i64).unwrap_or(0);

    let volumes_size: i64 = df
        .volumes
        .as_ref()
        .map(|volumes| {
            volumes
                .iter()
                .map(|v| v.usage_data.as_ref().map(|u| u.size).unwrap_or(0))
                .sum()
        })
        .unwrap_or(0);
    let volumes_count = df.volumes.as_ref().map(|v| v.len() as i64).unwrap_or(0);

    let build_cache_size: i64 = df
        .build_cache
        .as_ref()
        .map(|bc| bc.iter().map(|b| b.size.unwrap_or(0)).sum())
        .unwrap_or(0);
    let build_cache_count = df
        .build_cache
        .as_ref()
        .map(|bc| bc.len() as i64)
        .unwrap_or(0);

    let total_size = images_size + containers_size + volumes_size + build_cache_size;

    info!("System disk usage: total={} bytes", total_size);

    Ok(SystemDfResponse {
        images_size,
        containers_size,
        volumes_size,
        build_cache_size,
        total_size,
        images_count,
        containers_count,
        volumes_count,
        build_cache_count,
    })
}

#[tauri::command]
pub async fn system_prune_cmd(all: bool) -> Result<SystemPruneResult> {
    info!("Frontend requested system prune (all={})...", all);
    system_prune(all).await
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppUpdateInfo {
    pub update_available: bool,
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub release_notes: String,
    pub published_at: String,
}

#[tauri::command]
pub async fn check_app_update_cmd() -> Result<AppUpdateInfo> {
    #[derive(Deserialize)]
    struct GhRelease {
        tag_name: String,
        html_url: String,
        body: Option<String>,
        published_at: Option<String>,
    }

    const CURRENT_VERSION: &str = "1.0.0";
    const GITHUB_REPO: &str = "docsee-app/docsee";

    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");

    let client = reqwest::Client::builder()
        .user_agent("DocSee/1.0.0")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| DockerError::OperationFailed {
            message: e.to_string(),
        })?;

    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to check for updates: {e}"),
        })?;

    if !response.status().is_success() {
        return Ok(AppUpdateInfo {
            update_available: false,
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            release_url: String::new(),
            release_notes: String::new(),
            published_at: String::new(),
        });
    }

    let release: GhRelease = response
        .json()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to parse release info: {e}"),
        })?;

    let latest = release.tag_name.trim_start_matches('v').to_string();
    let update_available = semver_gt(&latest, CURRENT_VERSION);

    Ok(AppUpdateInfo {
        update_available,
        current_version: CURRENT_VERSION.to_string(),
        latest_version: latest,
        release_url: release.html_url,
        release_notes: release.body.unwrap_or_default(),
        published_at: release.published_at.unwrap_or_default(),
    })
}

fn semver_gt(a: &str, b: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let parts: Vec<&str> = s.split('.').collect();
        let get = |i: usize| parts.get(i).and_then(|v| v.parse().ok()).unwrap_or(0);
        (get(0), get(1), get(2))
    };
    parse(a) > parse(b)
}
