use crate::helm::{
    add_helm_repo, check_helm_available, get_helm_release_history, get_helm_values,
    install_helm_chart, list_helm_releases, list_helm_repos, rollback_helm_release,
    search_helm_charts, uninstall_helm_release, update_helm_repos, upgrade_helm_release, HelmChart,
    HelmRelease, HelmRepo,
};
use crate::utils::Result;

#[tauri::command]
pub async fn check_helm_cmd() -> Result<bool> {
    check_helm_available().await
}

#[tauri::command]
pub async fn list_helm_releases_cmd(namespace: Option<String>) -> Result<Vec<HelmRelease>> {
    list_helm_releases(namespace.as_deref()).await
}

#[tauri::command]
pub async fn install_helm_chart_cmd(
    release_name: String,
    chart: String,
    namespace: String,
    values: Option<String>,
    set_values: Option<Vec<String>>,
) -> Result<String> {
    install_helm_chart(
        &release_name,
        &chart,
        &namespace,
        values.as_deref(),
        set_values,
    )
    .await
}

#[tauri::command]
pub async fn upgrade_helm_release_cmd(
    release_name: String,
    chart: String,
    namespace: String,
    values: Option<String>,
) -> Result<String> {
    upgrade_helm_release(&release_name, &chart, &namespace, values.as_deref()).await
}

#[tauri::command]
pub async fn uninstall_helm_release_cmd(release_name: String, namespace: String) -> Result<String> {
    uninstall_helm_release(&release_name, &namespace).await
}

#[tauri::command]
pub async fn rollback_helm_release_cmd(
    release_name: String,
    revision: String,
    namespace: String,
) -> Result<String> {
    rollback_helm_release(&release_name, &revision, &namespace).await
}

#[tauri::command]
pub async fn get_helm_history_cmd(release_name: String, namespace: String) -> Result<String> {
    get_helm_release_history(&release_name, &namespace).await
}

#[tauri::command]
pub async fn list_helm_repos_cmd() -> Result<Vec<HelmRepo>> {
    list_helm_repos().await
}

#[tauri::command]
pub async fn add_helm_repo_cmd(name: String, url: String) -> Result<String> {
    add_helm_repo(&name, &url).await
}

#[tauri::command]
pub async fn update_helm_repos_cmd() -> Result<String> {
    update_helm_repos().await
}

#[tauri::command]
pub async fn search_helm_charts_cmd(keyword: String) -> Result<Vec<HelmChart>> {
    search_helm_charts(&keyword).await
}

#[tauri::command]
pub async fn get_helm_values_cmd(release_name: String, namespace: String) -> Result<String> {
    get_helm_values(&release_name, &namespace).await
}
