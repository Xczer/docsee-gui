use crate::docker::{
    commit_container, create_container, exec_container, export_container, get_container_diff,
    get_container_logs, get_container_stats, import_container, inspect_container, kill_container,
    list_containers, pause_container, remove_container, rename_container, restart_container,
    start_container, start_log_stream, start_stats_stream, stop_container, stop_log_stream,
    stop_stats_stream, unpause_container, update_container_resources, ContainerDetails,
    ContainerFsChange, ContainerListItem, ContainerLogLine, ContainerStatsData,
    CreateContainerConfig,
};
use crate::utils::Result;

#[tauri::command]
pub async fn get_containers(all: bool) -> Result<Vec<ContainerListItem>> {
    list_containers(all).await
}

#[tauri::command]
pub async fn get_container_details(id: String) -> Result<ContainerDetails> {
    inspect_container(&id).await
}

#[tauri::command]
pub async fn start_container_cmd(id: String) -> Result<()> {
    start_container(&id).await
}

#[tauri::command]
pub async fn stop_container_cmd(id: String, timeout: Option<i64>) -> Result<()> {
    stop_container(&id, timeout).await
}

#[tauri::command]
pub async fn restart_container_cmd(id: String, timeout: Option<i64>) -> Result<()> {
    restart_container(&id, timeout).await
}

#[tauri::command]
pub async fn remove_container_cmd(id: String, force: bool, remove_volumes: bool) -> Result<()> {
    remove_container(&id, force, remove_volumes).await
}

#[tauri::command]
pub async fn kill_container_cmd(id: String, signal: Option<String>) -> Result<()> {
    kill_container(&id, signal.as_deref()).await
}

#[tauri::command]
pub async fn get_container_stats_cmd(id: String) -> Result<ContainerStatsData> {
    get_container_stats(&id).await
}

#[tauri::command]
pub async fn get_container_logs_cmd(
    id: String,
    follow: Option<bool>,
    tail: Option<String>,
    since: Option<String>,
    until: Option<String>,
) -> Result<Vec<ContainerLogLine>> {
    get_container_logs(&id, follow.unwrap_or(false), tail, since, until).await
}

#[tauri::command]
pub async fn exec_container_cmd(
    id: String,
    cmd: Vec<String>,
    interactive: Option<bool>,
    tty: Option<bool>,
) -> Result<String> {
    exec_container(&id, cmd, interactive.unwrap_or(true), tty.unwrap_or(true)).await
}

#[tauri::command]
pub async fn create_container_cmd(config: CreateContainerConfig) -> Result<String> {
    create_container(config).await
}

#[tauri::command]
pub async fn pause_container_cmd(id: String) -> Result<()> {
    pause_container(&id).await
}

#[tauri::command]
pub async fn unpause_container_cmd(id: String) -> Result<()> {
    unpause_container(&id).await
}

#[tauri::command]
pub async fn rename_container_cmd(id: String, new_name: String) -> Result<()> {
    rename_container(&id, &new_name).await
}

#[tauri::command]
pub async fn commit_container_cmd(
    id: String,
    repo: String,
    tag: String,
    comment: String,
    author: String,
) -> Result<String> {
    commit_container(&id, &repo, &tag, &comment, &author).await
}

#[tauri::command]
pub async fn update_container_resources_cmd(
    id: String,
    memory_limit: Option<i64>,
    cpu_shares: Option<i64>,
    cpuset_cpus: Option<String>,
    restart_policy: Option<String>,
    restart_max_retries: Option<i64>,
) -> Result<()> {
    update_container_resources(
        &id,
        memory_limit,
        cpu_shares,
        cpuset_cpus,
        restart_policy,
        restart_max_retries,
    )
    .await
}

#[tauri::command]
pub async fn export_container_cmd(id: String, output_path: String) -> Result<()> {
    export_container(&id, &output_path).await
}

#[tauri::command]
pub async fn import_container_cmd(input_path: String, repo_tag: String) -> Result<String> {
    import_container(&input_path, &repo_tag).await
}

#[tauri::command]
pub async fn get_container_diff_cmd(id: String) -> Result<Vec<ContainerFsChange>> {
    get_container_diff(&id).await
}

#[tauri::command]
pub async fn update_restart_policy_cmd(
    id: String,
    policy: String,
    max_retries: Option<i64>,
) -> Result<()> {
    update_container_resources(&id, None, None, None, Some(policy), max_retries).await
}

// Streaming commands

#[tauri::command]
pub async fn start_log_stream_cmd(app: tauri::AppHandle, id: String, tail: u64) -> Result<()> {
    start_log_stream(app, &id, tail).await
}

#[tauri::command]
pub async fn stop_log_stream_cmd(id: String) -> Result<()> {
    stop_log_stream(&id).await
}

#[tauri::command]
pub async fn start_stats_stream_cmd(app: tauri::AppHandle, id: String) -> Result<()> {
    start_stats_stream(app, &id).await
}

#[tauri::command]
pub async fn stop_stats_stream_cmd(id: String) -> Result<()> {
    stop_stats_stream(&id).await
}
