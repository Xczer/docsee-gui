use crate::utils::{log_docker_operation, DockerError, Result};
use serde::{Deserialize, Serialize};
use tokio::process::Command as TokioCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmInfo {
    pub id: String,
    pub created_at: String,
    pub updated_at: String,
    pub node_addr: String,
    pub node_id: String,
    pub is_manager: bool,
    pub managers: u64,
    pub nodes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmNode {
    pub id: String,
    pub hostname: String,
    pub status: String,
    pub availability: String,
    pub role: String,
    pub engine_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmService {
    pub id: String,
    pub name: String,
    pub image: String,
    pub replicas: String,
    pub ports: String,
    pub mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmStack {
    pub name: String,
    pub services: i32,
    pub orchestrator: String,
}

pub async fn get_swarm_info() -> Result<SwarmInfo> {
    let output = TokioCommand::new("docker")
        .args(["info", "--format", "{{json .Swarm}}"])
        .output()
        .await
        .map_err(DockerError::Io)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(DockerError::OperationFailed {
            message: format!("Failed to get swarm info: {stderr}"),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value =
        serde_json::from_str(stdout.trim()).map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to parse swarm info: {e}"),
        })?;

    let info = SwarmInfo {
        id: json["Cluster"]["ID"].as_str().unwrap_or("").to_string(),
        created_at: json["Cluster"]["CreatedAt"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        updated_at: json["Cluster"]["UpdatedAt"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        node_addr: json["NodeAddr"].as_str().unwrap_or("").to_string(),
        node_id: json["NodeID"].as_str().unwrap_or("").to_string(),
        is_manager: json["ControlAvailable"].as_bool().unwrap_or(false),
        managers: json["Managers"].as_u64().unwrap_or(0),
        nodes: json["Nodes"].as_u64().unwrap_or(0),
    };

    log_docker_operation("get_swarm_info", true, None);
    Ok(info)
}

pub async fn list_swarm_nodes() -> Result<Vec<SwarmNode>> {
    let output = TokioCommand::new("docker")
        .args(["node", "ls", "--format", "{{json .}}"])
        .output()
        .await
        .map_err(DockerError::Io)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("not a swarm manager") || stderr.contains("This node is not") {
            return Ok(vec![]);
        }
        return Err(DockerError::OperationFailed {
            message: format!("Failed to list nodes: {stderr}"),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut nodes = Vec::new();
    for line in stdout.trim().lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(line.trim()) {
            nodes.push(SwarmNode {
                id: json["ID"].as_str().unwrap_or("").to_string(),
                hostname: json["Hostname"].as_str().unwrap_or("").to_string(),
                status: json["Status"].as_str().unwrap_or("").to_string(),
                availability: json["Availability"].as_str().unwrap_or("").to_string(),
                role: json["ManagerStatus"]
                    .as_str()
                    .unwrap_or("worker")
                    .to_string(),
                engine_version: json["EngineVersion"].as_str().unwrap_or("").to_string(),
            });
        }
    }

    log_docker_operation(
        "list_nodes",
        true,
        Some(&format!("found {} nodes", nodes.len())),
    );
    Ok(nodes)
}

pub async fn list_swarm_services() -> Result<Vec<SwarmService>> {
    let output = TokioCommand::new("docker")
        .args(["service", "ls", "--format", "{{json .}}"])
        .output()
        .await
        .map_err(DockerError::Io)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("not a swarm manager") || stderr.contains("This node is not") {
            return Ok(vec![]);
        }
        return Err(DockerError::OperationFailed {
            message: format!("Failed to list services: {stderr}"),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut services = Vec::new();
    for line in stdout.trim().lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(line.trim()) {
            services.push(SwarmService {
                id: json["ID"].as_str().unwrap_or("").to_string(),
                name: json["Name"].as_str().unwrap_or("").to_string(),
                image: json["Image"].as_str().unwrap_or("").to_string(),
                replicas: json["Replicas"].as_str().unwrap_or("0/0").to_string(),
                ports: json["Ports"].as_str().unwrap_or("").to_string(),
                mode: json["Mode"].as_str().unwrap_or("replicated").to_string(),
            });
        }
    }

    log_docker_operation(
        "list_services",
        true,
        Some(&format!("found {} services", services.len())),
    );
    Ok(services)
}

pub async fn get_service_logs(id: &str, tail: Option<u32>) -> Result<Vec<String>> {
    let tail_str = tail
        .map(|t| t.to_string())
        .unwrap_or_else(|| "200".to_string());
    let output = TokioCommand::new("docker")
        .args(["service", "logs", "--tail", &tail_str, "--timestamps", id])
        .output()
        .await
        .map_err(DockerError::Io)?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        log_docker_operation("service_logs", false, Some(&stderr));
        return Err(DockerError::OperationFailed {
            message: format!("Failed to get service logs: {stderr}"),
        });
    }

    let logs: Vec<String> = format!("{stdout}{stderr}")
        .lines()
        .map(|l| l.to_string())
        .collect();

    log_docker_operation("service_logs", true, Some(&format!("service {id}")));
    Ok(logs)
}

pub async fn scale_service(id: &str, replicas: u64) -> Result<()> {
    let output = TokioCommand::new("docker")
        .args(["service", "scale", &format!("{id}={replicas}")])
        .output()
        .await
        .map_err(DockerError::Io)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        log_docker_operation("scale_service", false, Some(&stderr));
        return Err(DockerError::OperationFailed {
            message: format!("docker service scale failed: {stderr}"),
        });
    }

    log_docker_operation(
        "scale_service",
        true,
        Some(&format!("service {id} scaled to {replicas}")),
    );
    Ok(())
}

pub async fn deploy_stack(compose_path: &str, stack_name: &str) -> Result<String> {
    let output = TokioCommand::new("docker")
        .args(["stack", "deploy", "-c", compose_path, stack_name])
        .output()
        .await
        .map_err(DockerError::Io)?;

    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    if !output.status.success() {
        log_docker_operation("deploy_stack", false, Some(&combined));
        return Err(DockerError::OperationFailed {
            message: format!("docker stack deploy failed: {combined}"),
        });
    }

    log_docker_operation("deploy_stack", true, Some(&format!("stack {stack_name}")));
    Ok(combined.trim().to_string())
}

pub async fn remove_stack(stack_name: &str) -> Result<String> {
    let output = TokioCommand::new("docker")
        .args(["stack", "rm", stack_name])
        .output()
        .await
        .map_err(DockerError::Io)?;

    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    if !output.status.success() {
        log_docker_operation("remove_stack", false, Some(&combined));
        return Err(DockerError::OperationFailed {
            message: format!("docker stack rm failed: {combined}"),
        });
    }

    log_docker_operation("remove_stack", true, Some(&format!("stack {stack_name}")));
    Ok(combined.trim().to_string())
}

pub async fn list_stacks() -> Result<Vec<SwarmStack>> {
    let output = TokioCommand::new("docker")
        .args(["stack", "ls", "--format", "{{json .}}"])
        .output()
        .await
        .map_err(DockerError::Io)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("not a docker command") || stderr.contains("not a swarm manager") {
            return Ok(vec![]);
        }
        return Err(DockerError::OperationFailed {
            message: format!("docker stack ls failed: {stderr}"),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut stacks = Vec::new();
    for line in stdout.trim().lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(line.trim()) {
            let services = json["Services"]
                .as_str()
                .and_then(|s| s.parse::<i32>().ok())
                .or_else(|| json["Services"].as_i64().map(|n| n as i32))
                .unwrap_or(0);
            stacks.push(SwarmStack {
                name: json["Name"].as_str().unwrap_or("").to_string(),
                services,
                orchestrator: json["Orchestrator"].as_str().unwrap_or("Swarm").to_string(),
            });
        }
    }

    log_docker_operation(
        "list_stacks",
        true,
        Some(&format!("found {} stacks", stacks.len())),
    );
    Ok(stacks)
}
