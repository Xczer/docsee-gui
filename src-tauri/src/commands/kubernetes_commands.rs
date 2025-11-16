use crate::kubernetes::{
    check_kubectl_available, delete_resource, describe_resource, get_deployments, get_k8s_contexts,
    get_namespaces, get_pod_logs, get_pods, get_services, restart_deployment, scale_deployment,
    start_k8s_exec, stop_k8s_exec, switch_k8s_context, write_k8s_exec_input, K8sContext,
    K8sDeployment, K8sNamespace, K8sPod, K8sService,
};
use crate::utils::Result;

#[tauri::command]
pub async fn check_kubectl_cmd() -> Result<bool> {
    check_kubectl_available().await
}

#[tauri::command]
pub async fn get_k8s_contexts_cmd() -> Result<Vec<K8sContext>> {
    get_k8s_contexts().await
}

#[tauri::command]
pub async fn switch_k8s_context_cmd(name: String) -> Result<String> {
    switch_k8s_context(&name).await
}

#[tauri::command]
pub async fn get_k8s_namespaces_cmd() -> Result<Vec<K8sNamespace>> {
    get_namespaces().await
}

#[tauri::command]
pub async fn get_k8s_pods_cmd(namespace: String) -> Result<Vec<K8sPod>> {
    get_pods(&namespace).await
}

#[tauri::command]
pub async fn get_k8s_pod_logs_cmd(
    namespace: String,
    pod: String,
    container: Option<String>,
    tail: Option<u32>,
) -> Result<String> {
    get_pod_logs(&namespace, &pod, container.as_deref(), tail).await
}

#[tauri::command]
pub async fn describe_k8s_resource_cmd(
    namespace: String,
    resource_type: String,
    name: String,
) -> Result<String> {
    describe_resource(&namespace, &resource_type, &name).await
}

#[tauri::command]
pub async fn get_k8s_deployments_cmd(namespace: String) -> Result<Vec<K8sDeployment>> {
    get_deployments(&namespace).await
}

#[tauri::command]
pub async fn get_k8s_services_cmd(namespace: String) -> Result<Vec<K8sService>> {
    get_services(&namespace).await
}

#[tauri::command]
pub async fn delete_k8s_resource_cmd(
    namespace: String,
    resource_type: String,
    name: String,
) -> Result<String> {
    delete_resource(&namespace, &resource_type, &name).await
}

#[tauri::command]
pub async fn scale_k8s_deployment_cmd(
    namespace: String,
    name: String,
    replicas: u32,
) -> Result<String> {
    scale_deployment(&namespace, &name, replicas).await
}

#[tauri::command]
pub async fn restart_k8s_deployment_cmd(namespace: String, name: String) -> Result<String> {
    restart_deployment(&namespace, &name).await
}

#[tauri::command]
pub async fn start_k8s_exec_cmd(
    app: tauri::AppHandle,
    namespace: String,
    pod: String,
    container: Option<String>,
    shell: String,
) -> Result<String> {
    start_k8s_exec(app, &namespace, &pod, container.as_deref(), &shell).await
}

#[tauri::command]
pub async fn write_k8s_exec_input_cmd(session_id: String, data: Vec<u8>) -> Result<()> {
    write_k8s_exec_input(&session_id, data).await
}

#[tauri::command]
pub async fn stop_k8s_exec_cmd(session_id: String) -> Result<()> {
    stop_k8s_exec(&session_id).await
}
