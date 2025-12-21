use crate::docker::swarm::{
    deploy_stack, get_service_logs, get_swarm_info, list_stacks, list_swarm_nodes,
    list_swarm_services, remove_stack, scale_service, SwarmInfo, SwarmNode, SwarmService,
    SwarmStack,
};
use crate::utils::Result;

#[tauri::command]
pub async fn get_swarm_info_cmd() -> Result<SwarmInfo> {
    get_swarm_info().await
}

#[tauri::command]
pub async fn list_swarm_nodes_cmd() -> Result<Vec<SwarmNode>> {
    list_swarm_nodes().await
}

#[tauri::command]
pub async fn list_swarm_services_cmd() -> Result<Vec<SwarmService>> {
    list_swarm_services().await
}

#[tauri::command]
pub async fn get_service_logs_cmd(id: String, tail: Option<u32>) -> Result<Vec<String>> {
    get_service_logs(&id, tail).await
}

#[tauri::command]
pub async fn scale_service_cmd(id: String, replicas: u64) -> Result<()> {
    scale_service(&id, replicas).await
}

#[tauri::command]
pub async fn deploy_stack_cmd(compose_path: String, stack_name: String) -> Result<String> {
    deploy_stack(&compose_path, &stack_name).await
}

#[tauri::command]
pub async fn remove_stack_cmd(stack_name: String) -> Result<String> {
    remove_stack(&stack_name).await
}

#[tauri::command]
pub async fn list_stacks_cmd() -> Result<Vec<SwarmStack>> {
    list_stacks().await
}
