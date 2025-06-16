use crate::docker::client::DOCKER_CLIENT;
use crate::docker::streaming::STREAM_MANAGER;
use crate::utils::{log_docker_operation, DockerError, Result};
use bollard::container::LogOutput;
use bollard::container::Stats;
use bollard::container::{
    Config, InspectContainerOptions, KillContainerOptions, ListContainersOptions, LogsOptions,
    RemoveContainerOptions, RenameContainerOptions, RestartContainerOptions, StartContainerOptions,
    StatsOptions, StopContainerOptions,
};
use bollard::exec::{CreateExecOptions, StartExecResults};
use bollard::image::CommitContainerOptions;
use bollard::models::{ContainerInspectResponse, ContainerSummary};
use futures_util::stream::TryStreamExt;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::Emitter;
use tokio::process::Command as TokioCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerListItem {
    pub id: String,
    pub names: Vec<String>,
    pub image: String,
    pub image_id: String,
    pub command: String,
    pub created: i64,
    pub state: String,
    pub status: String,
    pub ports: Vec<ContainerPort>,
    pub labels: HashMap<String, String>,
    pub size_rw: Option<i64>,
    pub size_root_fs: Option<i64>,
    pub host_config: ContainerHostConfig,
    pub network_settings: ContainerNetworkSettings,
    pub mounts: Vec<ContainerMount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerPort {
    pub ip: Option<String>,
    pub private_port: u16,
    pub public_port: Option<u16>,
    pub r#type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerHostConfig {
    pub network_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerNetworkSettings {
    pub networks: HashMap<String, ContainerNetwork>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerNetwork {
    pub network_id: String,
    pub endpoint_id: String,
    pub gateway: String,
    pub ip_address: String,
    pub ip_prefix_len: i64,
    pub ipv6_gateway: String,
    pub global_ipv6_address: String,
    pub global_ipv6_prefix_len: i64,
    pub mac_address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerMount {
    pub r#type: String,
    pub name: Option<String>,
    pub source: String,
    pub destination: String,
    pub driver: Option<String>,
    pub mode: String,
    pub rw: bool,
    pub propagation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerDetails {
    pub id: String,
    pub created: String,
    pub path: String,
    pub args: Vec<String>,
    pub state: ContainerState,
    pub image: String,
    pub name: String,
    pub restart_count: i64,
    pub driver: String,
    pub platform: String,
    pub mount_label: String,
    pub process_label: String,
    pub app_armor_profile: String,
    pub exec_ids: Option<Vec<String>>,
    pub host_config: serde_json::Value,
    pub graph_driver: GraphDriver,
    pub size_rw: Option<i64>,
    pub size_root_fs: Option<i64>,
    pub mounts: Vec<ContainerMount>,
    pub config: serde_json::Value,
    pub network_settings: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerState {
    pub status: String,
    pub running: bool,
    pub paused: bool,
    pub restarting: bool,
    pub oom_killed: bool,
    pub dead: bool,
    pub pid: i64,
    pub exit_code: i64,
    pub error: String,
    pub started_at: String,
    pub finished_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphDriver {
    pub name: String,
    pub data: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerStatsData {
    pub id: String,
    pub name: String,
    pub read: String,
    pub preread: String,
    pub pids_stats: Option<serde_json::Value>,
    pub blkio_stats: Option<serde_json::Value>,
    pub num_procs: u32,
    pub storage_stats: Option<serde_json::Value>,
    pub cpu_stats: Option<serde_json::Value>,
    pub precpu_stats: Option<serde_json::Value>,
    pub memory_stats: Option<serde_json::Value>,
    pub networks: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerLogLine {
    pub timestamp: Option<String>,
    pub stream: String, // "stdout" or "stderr"
    pub content: String,
}

pub async fn list_containers(all: bool) -> Result<Vec<ContainerListItem>> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(ListContainersOptions::<String> {
        all,
        ..Default::default()
    });

    match client.list_containers(options).await {
        Ok(containers) => {
            let result: Vec<ContainerListItem> = containers
                .into_iter()
                .map(convert_container_summary)
                .collect();

            log_docker_operation(
                "list_containers",
                true,
                Some(&format!("Found {} containers", result.len())),
            );
            Ok(result)
        }
        Err(e) => {
            log_docker_operation("list_containers", false, Some(&e.to_string()));
            Err(DockerError::Connection(e))
        }
    }
}

pub async fn exec_container(
    id: &str,
    cmd: Vec<String>,
    interactive: bool,
    tty: bool,
) -> Result<String> {
    let client = DOCKER_CLIENT.get_client().await?;

    let exec_options = CreateExecOptions {
        attach_stdout: Some(true),
        attach_stderr: Some(true),
        attach_stdin: Some(interactive),
        tty: Some(tty),
        cmd: Some(cmd),
        ..Default::default()
    };

    match client.create_exec(id, exec_options).await {
        Ok(exec_created) => match client.start_exec(&exec_created.id, None).await {
            Ok(StartExecResults::Attached { mut output, .. }) => {
                let mut result = String::new();
                while let Some(chunk) = output.try_next().await.map_err(DockerError::Connection)? {
                    result.push_str(&String::from_utf8_lossy(&chunk.into_bytes()));
                }

                log_docker_operation(
                    "exec_container",
                    true,
                    Some(&format!("Executed command in container {id}")),
                );
                Ok(result)
            }
            Ok(StartExecResults::Detached) => {
                log_docker_operation(
                    "exec_container",
                    true,
                    Some(&format!("Executed detached command in container {id}")),
                );
                Ok("Command executed in detached mode".to_string())
            }
            Err(e) => {
                log_docker_operation("exec_container", false, Some(&e.to_string()));
                if e.to_string().contains("404") {
                    Err(DockerError::ContainerNotFound { id: id.to_string() })
                } else {
                    Err(DockerError::Connection(e))
                }
            }
        },
        Err(e) => {
            log_docker_operation("exec_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn inspect_container(id: &str) -> Result<ContainerDetails> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(InspectContainerOptions { size: true });

    match client.inspect_container(id, options).await {
        Ok(container) => {
            let result = convert_container_inspect(container);
            log_docker_operation(
                "inspect_container",
                true,
                Some(&format!("Inspected container {id}")),
            );
            Ok(result)
        }
        Err(e) => {
            log_docker_operation("inspect_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn start_container(id: &str) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    match client
        .start_container(id, None::<StartContainerOptions<String>>)
        .await
    {
        Ok(_) => {
            log_docker_operation(
                "start_container",
                true,
                Some(&format!("Started container {id}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("start_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn stop_container(id: &str, timeout: Option<i64>) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = StopContainerOptions {
        t: timeout.unwrap_or(10), // stop grace period in seconds
    };

    match client.stop_container(id, Some(options)).await {
        Ok(_) => {
            log_docker_operation(
                "stop_container",
                true,
                Some(&format!("Stopped container {id}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("stop_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn restart_container(id: &str, timeout: Option<i64>) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = RestartContainerOptions {
        t: timeout.unwrap_or(10) as isize, // yaha restart wale option isize maangta hai, stop wala i64
    };

    match client.restart_container(id, Some(options)).await {
        Ok(_) => {
            log_docker_operation(
                "restart_container",
                true,
                Some(&format!("Restarted container {id}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("restart_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn remove_container(id: &str, force: bool, remove_volumes: bool) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(RemoveContainerOptions {
        force,
        v: remove_volumes,
        ..Default::default()
    });

    match client.remove_container(id, options).await {
        Ok(_) => {
            log_docker_operation(
                "remove_container",
                true,
                Some(&format!("Removed container {id}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("remove_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn kill_container(id: &str, signal: Option<&str>) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(KillContainerOptions {
        signal: signal.unwrap_or("SIGKILL"),
    });

    match client.kill_container(id, options).await {
        Ok(_) => {
            log_docker_operation(
                "kill_container",
                true,
                Some(&format!("Killed container {id}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("kill_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn get_container_stats(id: &str) -> Result<ContainerStatsData> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(StatsOptions {
        stream: false,
        one_shot: true,
    });

    match client.stats(id, options).try_collect::<Vec<_>>().await {
        Ok(mut stats) => {
            if let Some(stat) = stats.pop() {
                let result = convert_container_stats(stat);
                log_docker_operation(
                    "get_container_stats",
                    true,
                    Some(&format!("Retrieved stats for container {id}")),
                );
                Ok(result)
            } else {
                Err(DockerError::OperationFailed {
                    message: "No stats data received".to_string(),
                })
            }
        }
        Err(e) => {
            log_docker_operation("get_container_stats", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

#[allow(clippy::needless_update)]
pub async fn get_container_logs(
    id: &str,
    follow: bool,
    tail: Option<String>,
    since: Option<String>,
    until: Option<String>,
) -> Result<Vec<ContainerLogLine>> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(LogsOptions::<String> {
        stdout: true,
        stderr: true,
        follow,
        timestamps: true,
        tail: tail.unwrap_or_else(|| "100".to_string()),
        since: since.and_then(|s| s.parse::<i64>().ok()).unwrap_or(0),
        until: until.and_then(|s| s.parse::<i64>().ok()).unwrap_or(0),
        ..Default::default()
    });

    match client.logs(id, options).try_collect::<Vec<_>>().await {
        Ok(logs) => {
            let mut result = Vec::new();

            for log_output in logs {
                let content = String::from_utf8_lossy(&log_output.into_bytes()).to_string();

                // docker line looks like "2024-01-01T12:00:00.000000000Z message", split on first space
                let (timestamp, cleaned_content) = if content.starts_with(char::is_numeric) {
                    if let Some(space_pos) = content.find(' ') {
                        let (ts, msg) = content.split_at(space_pos);
                        (Some(ts.to_string()), msg.trim_start().to_string())
                    } else {
                        (None, content)
                    }
                } else {
                    (None, content)
                };

                result.push(ContainerLogLine {
                    timestamp,
                    stream: "stdout".to_string(), // non-follow mode mein stdout/stderr alag nahi aata, sabko stdout maan lete hain
                    content: cleaned_content,
                });
            }

            log_docker_operation(
                "get_container_logs",
                true,
                Some(&format!(
                    "Retrieved {} log lines for container {}",
                    result.len(),
                    id
                )),
            );
            Ok(result)
        }
        Err(e) => {
            log_docker_operation("get_container_logs", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn rename_container(id: &str, new_name: &str) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = RenameContainerOptions {
        name: new_name.to_string(),
    };

    match client.rename_container(id, options).await {
        Ok(_) => {
            log_docker_operation(
                "rename_container",
                true,
                Some(&format!("Renamed container {id} to {new_name}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("rename_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn commit_container(
    id: &str,
    repo: &str,
    tag: &str,
    comment: &str,
    author: &str,
) -> Result<String> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = CommitContainerOptions {
        container: id,
        repo,
        tag,
        comment,
        author,
        ..Default::default()
    };

    match client
        .commit_container(options, Config::<String>::default())
        .await
    {
        Ok(result) => {
            let image_id = result.id.unwrap_or_default();
            log_docker_operation(
                "commit_container",
                true,
                Some(&format!(
                    "Committed container {id} as {repo}:{tag} -> {image_id}"
                )),
            );
            Ok(image_id)
        }
        Err(e) => {
            log_docker_operation("commit_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn update_container_resources(
    id: &str,
    memory_limit: Option<i64>,
    cpu_shares: Option<i64>,
    cpuset_cpus: Option<String>,
    restart_policy: Option<String>,
    restart_max_retries: Option<i64>,
) -> Result<()> {
    let mut args = vec!["update".to_string()];

    if let Some(mem) = memory_limit {
        args.push("--memory".to_string());
        args.push(mem.to_string());
    }

    if let Some(cpu) = cpu_shares {
        args.push("--cpu-shares".to_string());
        args.push(cpu.to_string());
    }

    if let Some(ref cpus) = cpuset_cpus {
        args.push("--cpuset-cpus".to_string());
        args.push(cpus.clone());
    }

    if let Some(ref policy) = restart_policy {
        let restart_value = if policy == "on-failure" {
            if let Some(retries) = restart_max_retries {
                format!("on-failure:{retries}")
            } else {
                policy.clone()
            }
        } else {
            policy.clone()
        };
        args.push("--restart".to_string());
        args.push(restart_value);
    }

    args.push(id.to_string());

    let output = TokioCommand::new("docker")
        .args(&args)
        .output()
        .await
        .map_err(DockerError::Io)?;

    if output.status.success() {
        log_docker_operation(
            "update_container_resources",
            true,
            Some(&format!("Updated resources for container {id}")),
        );
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        log_docker_operation("update_container_resources", false, Some(&stderr));
        Err(DockerError::OperationFailed { message: stderr })
    }
}

pub async fn export_container(id: &str, output_path: &str) -> Result<()> {
    let output = TokioCommand::new("docker")
        .args(["export", "-o", output_path, id])
        .output()
        .await
        .map_err(DockerError::Io)?;

    if output.status.success() {
        log_docker_operation(
            "export_container",
            true,
            Some(&format!("Exported container {id} to {output_path}")),
        );
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        log_docker_operation("export_container", false, Some(&stderr));
        Err(DockerError::OperationFailed { message: stderr })
    }
}

pub async fn import_container(input_path: &str, repo_tag: &str) -> Result<String> {
    let output = TokioCommand::new("docker")
        .args(["import", input_path, repo_tag])
        .output()
        .await
        .map_err(DockerError::Io)?;

    if output.status.success() {
        let image_id = String::from_utf8_lossy(&output.stdout).trim().to_string();
        log_docker_operation(
            "import_container",
            true,
            Some(&format!(
                "Imported {input_path} as {repo_tag} -> {image_id}"
            )),
        );
        Ok(image_id)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        log_docker_operation("import_container", false, Some(&stderr));
        Err(DockerError::OperationFailed { message: stderr })
    }
}

// Pause/Unpause containers

pub async fn pause_container(id: &str) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;
    match client.pause_container(id).await {
        Ok(_) => {
            log_docker_operation(
                "pause_container",
                true,
                Some(&format!("Paused container {id}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("pause_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn unpause_container(id: &str) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;
    match client.unpause_container(id).await {
        Ok(_) => {
            log_docker_operation(
                "unpause_container",
                true,
                Some(&format!("Unpaused container {id}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("unpause_container", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ContainerNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

// Container creation

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateContainerConfig {
    pub name: Option<String>,
    pub image: String,
    pub cmd: Option<Vec<String>>,
    pub env: Option<Vec<String>>,
    pub ports: Option<HashMap<String, Vec<PortBinding>>>,
    pub volumes: Option<Vec<String>>,
    pub restart_policy: Option<String>,
    pub memory_limit: Option<i64>,
    pub cpu_shares: Option<i64>,
    pub network_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortBinding {
    pub host_ip: Option<String>,
    pub host_port: String,
}

pub async fn create_container(config: CreateContainerConfig) -> Result<String> {
    use bollard::container::CreateContainerOptions;
    use bollard::models::{
        HostConfig, PortBinding as BollardPortBinding, RestartPolicy, RestartPolicyNameEnum,
    };

    let client = DOCKER_CLIENT.get_client().await?;

    let options = config.name.as_ref().map(|name| CreateContainerOptions {
        name: name.clone(),
        platform: None,
    });

    let port_bindings = config.ports.as_ref().map(|ports| {
        ports
            .iter()
            .map(|(container_port, bindings)| {
                (
                    container_port.clone(),
                    Some(
                        bindings
                            .iter()
                            .map(|b| BollardPortBinding {
                                host_ip: b.host_ip.clone(),
                                host_port: Some(b.host_port.clone()),
                            })
                            .collect::<Vec<_>>(),
                    ),
                )
            })
            .collect::<HashMap<_, _>>()
    });

    let exposed_ports = config.ports.as_ref().map(|ports| {
        ports
            .keys()
            .map(|port| (port.clone(), HashMap::new()))
            .collect::<HashMap<_, _>>()
    });

    let restart_policy = config.restart_policy.as_ref().map(|policy| {
        let name = match policy.as_str() {
            "always" => Some(RestartPolicyNameEnum::ALWAYS),
            "unless-stopped" => Some(RestartPolicyNameEnum::UNLESS_STOPPED),
            "on-failure" => Some(RestartPolicyNameEnum::ON_FAILURE),
            _ => Some(RestartPolicyNameEnum::NO),
        };
        RestartPolicy {
            name,
            maximum_retry_count: None,
        }
    });

    let host_config = Some(HostConfig {
        port_bindings,
        restart_policy,
        binds: config.volumes.clone(),
        memory: config.memory_limit,
        cpu_shares: config.cpu_shares,
        network_mode: config.network_mode.clone(),
        ..Default::default()
    });

    let container_config = bollard::container::Config {
        image: Some(config.image.clone()),
        cmd: config.cmd,
        env: config.env,
        exposed_ports,
        host_config,
        ..Default::default()
    };

    match client.create_container(options, container_config).await {
        Ok(response) => {
            log_docker_operation(
                "create_container",
                true,
                Some(&format!("Created container {}", response.id)),
            );
            Ok(response.id)
        }
        Err(e) => {
            log_docker_operation("create_container", false, Some(&e.to_string()));
            Err(DockerError::Connection(e))
        }
    }
}

// Streaming payload types

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogStreamPayload {
    pub container_id: String,
    pub message: String,
    pub stream_type: String,
    pub timestamp: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsStreamPayload {
    pub container_id: String,
    pub cpu_percent: f64,
    pub memory_usage: u64,
    pub memory_limit: u64,
    pub memory_percent: f64,
    pub network_rx: u64,
    pub network_tx: u64,
    pub block_read: u64,
    pub block_write: u64,
    pub pids: u64,
    pub timestamp: String,
}

// Log streaming

pub async fn start_log_stream(app: tauri::AppHandle, id: &str, tail: u64) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;
    let container_id = id.to_string();

    let options = Some(LogsOptions::<String> {
        follow: true,
        stdout: true,
        stderr: true,
        tail: tail.to_string(),
        timestamps: true,
        ..Default::default()
    });

    let mut stream = client.logs(&container_id, options);
    let stream_key = format!("logs-{}", container_id);
    let cid = container_id.clone();

    let handle = tokio::spawn(async move {
        while let Some(result) = stream.next().await {
            match result {
                Ok(output) => {
                    let (stream_type, raw) = match &output {
                        LogOutput::StdOut { message } => (
                            "stdout".to_string(),
                            String::from_utf8_lossy(message).to_string(),
                        ),
                        LogOutput::StdErr { message } => (
                            "stderr".to_string(),
                            String::from_utf8_lossy(message).to_string(),
                        ),
                        LogOutput::StdIn { message } => (
                            "stdin".to_string(),
                            String::from_utf8_lossy(message).to_string(),
                        ),
                        LogOutput::Console { message } => (
                            "console".to_string(),
                            String::from_utf8_lossy(message).to_string(),
                        ),
                    };

                    let (timestamp, message) = if raw.starts_with(|c: char| c.is_ascii_digit()) {
                        if let Some(space_pos) = raw.find(' ') {
                            let (ts, msg) = raw.split_at(space_pos);
                            (Some(ts.to_string()), msg.trim_start().to_string())
                        } else {
                            (None, raw)
                        }
                    } else {
                        (None, raw)
                    };

                    let payload = LogStreamPayload {
                        container_id: cid.clone(),
                        message,
                        stream_type,
                        timestamp,
                    };

                    if app.emit("container-logs", &payload).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!("Log stream error for container {}: {}", cid, e);
                    break;
                }
            }
        }
    });

    STREAM_MANAGER.start_stream(stream_key, handle).await;

    log_docker_operation(
        "start_log_stream",
        true,
        Some(&format!("Started log stream for container {id}")),
    );

    Ok(())
}

pub async fn stop_log_stream(id: &str) -> Result<()> {
    let stream_key = format!("logs-{}", id);
    STREAM_MANAGER.stop_stream(&stream_key).await;

    log_docker_operation(
        "stop_log_stream",
        true,
        Some(&format!("Stopped log stream for container {id}")),
    );

    Ok(())
}

// Stats streaming

pub async fn start_stats_stream(app: tauri::AppHandle, id: &str) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;
    let container_id = id.to_string();

    let options = Some(StatsOptions {
        stream: true,
        one_shot: false,
    });

    let mut stream = client.stats(&container_id, options);
    let stream_key = format!("stats-{}", container_id);
    let cid = container_id.clone();

    let handle = tokio::spawn(async move {
        let mut prev_cpu: u64 = 0;
        let mut prev_system: u64 = 0;

        while let Some(result) = stream.next().await {
            match result {
                Ok(stats) => {
                    let cpu_delta = stats
                        .cpu_stats
                        .cpu_usage
                        .total_usage
                        .saturating_sub(prev_cpu);
                    let system_delta = stats
                        .cpu_stats
                        .system_cpu_usage
                        .unwrap_or(0)
                        .saturating_sub(prev_system);
                    let online_cpus = stats.cpu_stats.online_cpus.unwrap_or(1) as f64;

                    let cpu_percent = if system_delta > 0 && cpu_delta > 0 {
                        (cpu_delta as f64 / system_delta as f64) * online_cpus * 100.0
                    } else {
                        0.0
                    };

                    prev_cpu = stats.cpu_stats.cpu_usage.total_usage;
                    prev_system = stats.cpu_stats.system_cpu_usage.unwrap_or(0);

                    let memory_usage = stats.memory_stats.usage.unwrap_or(0);
                    let memory_limit = stats.memory_stats.limit.unwrap_or(1);
                    let memory_percent = if memory_limit > 0 {
                        (memory_usage as f64 / memory_limit as f64) * 100.0
                    } else {
                        0.0
                    };

                    let (mut network_rx, mut network_tx) = (0u64, 0u64);
                    if let Some(ref networks) = stats.networks {
                        for (_name, net) in networks {
                            network_rx += net.rx_bytes;
                            network_tx += net.tx_bytes;
                        }
                    }

                    let (mut block_read, mut block_write) = (0u64, 0u64);
                    if let Some(ref io_stats) = stats.blkio_stats.io_service_bytes_recursive {
                        for entry in io_stats {
                            match entry.op.as_str() {
                                "read" | "Read" => block_read += entry.value,
                                "write" | "Write" => block_write += entry.value,
                                _ => {}
                            }
                        }
                    }

                    let pids = stats.pids_stats.current.unwrap_or(0);

                    let payload = StatsStreamPayload {
                        container_id: cid.clone(),
                        cpu_percent,
                        memory_usage,
                        memory_limit,
                        memory_percent,
                        network_rx,
                        network_tx,
                        block_read,
                        block_write,
                        pids,
                        timestamp: stats.read,
                    };

                    if app.emit("container-stats", &payload).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!("Stats stream error for container {}: {}", cid, e);
                    break;
                }
            }
        }
    });

    STREAM_MANAGER.start_stream(stream_key, handle).await;

    log_docker_operation(
        "start_stats_stream",
        true,
        Some(&format!("Started stats stream for container {id}")),
    );

    Ok(())
}

pub async fn stop_stats_stream(id: &str) -> Result<()> {
    let stream_key = format!("stats-{}", id);
    STREAM_MANAGER.stop_stream(&stream_key).await;

    log_docker_operation(
        "stop_stats_stream",
        true,
        Some(&format!("Stopped stats stream for container {id}")),
    );

    Ok(())
}

// bollard structs -> our own types, sab jagah unwrap_or_default kyunki docker aadha data optional bhejta hai
fn convert_container_summary(container: ContainerSummary) -> ContainerListItem {
    ContainerListItem {
        id: container.id.unwrap_or_default(),
        names: container.names.unwrap_or_default(),
        image: container.image.unwrap_or_default(),
        image_id: container.image_id.unwrap_or_default(),
        command: container.command.unwrap_or_default(),
        created: container.created.unwrap_or_default(),
        state: container.state.unwrap_or_default(),
        status: container.status.unwrap_or_default(),
        ports: container
            .ports
            .unwrap_or_default()
            .into_iter()
            .map(|p| ContainerPort {
                ip: p.ip,
                private_port: p.private_port,
                public_port: p.public_port,
                r#type: p.typ.as_ref().map(|t| t.to_string()).unwrap_or_default(),
            })
            .collect(),
        labels: container.labels.unwrap_or_default(),
        size_rw: container.size_rw,
        size_root_fs: container.size_root_fs,
        host_config: ContainerHostConfig {
            network_mode: container
                .host_config
                .and_then(|hc| hc.network_mode)
                .unwrap_or_default(),
        },
        network_settings: ContainerNetworkSettings {
            networks: container
                .network_settings
                .and_then(|ns| ns.networks)
                .unwrap_or_default()
                .into_iter()
                .map(|(k, v)| {
                    (
                        k,
                        ContainerNetwork {
                            network_id: v.network_id.unwrap_or_default(),
                            endpoint_id: v.endpoint_id.unwrap_or_default(),
                            gateway: v.gateway.unwrap_or_default(),
                            ip_address: v.ip_address.unwrap_or_default(),
                            ip_prefix_len: v.ip_prefix_len.unwrap_or_default(),
                            ipv6_gateway: v.ipv6_gateway.unwrap_or_default(),
                            global_ipv6_address: v.global_ipv6_address.unwrap_or_default(),
                            global_ipv6_prefix_len: v.global_ipv6_prefix_len.unwrap_or_default(),
                            mac_address: v.mac_address.unwrap_or_default(),
                        },
                    )
                })
                .collect(),
        },
        mounts: container
            .mounts
            .unwrap_or_default()
            .into_iter()
            .map(|m| ContainerMount {
                r#type: m.typ.as_ref().map(|t| t.to_string()).unwrap_or_default(),
                name: m.name,
                source: m.source.unwrap_or_default(),
                destination: m.destination.unwrap_or_default(),
                driver: m.driver,
                mode: m.mode.unwrap_or_default(),
                rw: m.rw.unwrap_or_default(),
                propagation: m.propagation.unwrap_or_default(),
            })
            .collect(),
    }
}

fn convert_container_inspect(container: ContainerInspectResponse) -> ContainerDetails {
    ContainerDetails {
        id: container.id.unwrap_or_default(),
        created: container.created.unwrap_or_default(),
        path: container.path.unwrap_or_default(),
        args: container.args.unwrap_or_default(),
        state: ContainerState {
            status: container
                .state
                .as_ref()
                .and_then(|s| s.status.as_ref())
                .map(|s| s.to_string())
                .unwrap_or_default(),
            running: container
                .state
                .as_ref()
                .and_then(|s| s.running)
                .unwrap_or_default(),
            paused: container
                .state
                .as_ref()
                .and_then(|s| s.paused)
                .unwrap_or_default(),
            restarting: container
                .state
                .as_ref()
                .and_then(|s| s.restarting)
                .unwrap_or_default(),
            oom_killed: container
                .state
                .as_ref()
                .and_then(|s| s.oom_killed)
                .unwrap_or_default(),
            dead: container
                .state
                .as_ref()
                .and_then(|s| s.dead)
                .unwrap_or_default(),
            pid: container
                .state
                .as_ref()
                .and_then(|s| s.pid)
                .unwrap_or_default(),
            exit_code: container
                .state
                .as_ref()
                .and_then(|s| s.exit_code)
                .unwrap_or_default(),
            error: container
                .state
                .as_ref()
                .and_then(|s| s.error.clone())
                .unwrap_or_default(),
            started_at: container
                .state
                .as_ref()
                .and_then(|s| s.started_at.clone())
                .unwrap_or_default(),
            finished_at: container
                .state
                .as_ref()
                .and_then(|s| s.finished_at.clone())
                .unwrap_or_default(),
        },
        image: container.image.unwrap_or_default(),
        name: container.name.unwrap_or_default(),
        restart_count: container.restart_count.unwrap_or_default(),
        driver: container.driver.unwrap_or_default(),
        platform: container.platform.unwrap_or_default(),
        mount_label: container.mount_label.unwrap_or_default(),
        process_label: container.process_label.unwrap_or_default(),
        app_armor_profile: container.app_armor_profile.unwrap_or_default(),
        exec_ids: container.exec_ids,
        host_config: serde_json::to_value(&container.host_config).unwrap_or_default(),
        graph_driver: GraphDriver {
            name: container
                .graph_driver
                .as_ref()
                .map(|gd| gd.name.clone())
                .unwrap_or_default(),
            data: container
                .graph_driver
                .as_ref()
                .map(|gd| gd.data.clone())
                .unwrap_or_default(),
        },
        size_rw: container.size_rw,
        size_root_fs: container.size_root_fs,
        mounts: container
            .mounts
            .unwrap_or_default()
            .into_iter()
            .map(|m| ContainerMount {
                r#type: m.typ.as_ref().map(|t| t.to_string()).unwrap_or_default(),
                name: m.name,
                source: m.source.unwrap_or_default(),
                destination: m.destination.unwrap_or_default(),
                driver: m.driver,
                mode: m.mode.unwrap_or_default(),
                rw: m.rw.unwrap_or_default(),
                propagation: m.propagation.unwrap_or_default(),
            })
            .collect(),
        config: serde_json::to_value(&container.config).unwrap_or_default(),
        network_settings: serde_json::to_value(&container.network_settings).unwrap_or_default(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerFsChange {
    pub kind: String,
    pub path: String,
}

pub async fn get_container_diff(id: &str) -> Result<Vec<ContainerFsChange>> {
    let output = TokioCommand::new("docker")
        .args(["diff", id])
        .output()
        .await
        .map_err(DockerError::Io)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(DockerError::OperationFailed { message: stderr });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut changes = Vec::new();
    for line in stdout.lines() {
        if line.len() < 3 {
            continue;
        }
        let kind = match &line[0..1] {
            "A" => "Added",
            "D" => "Deleted",
            "C" => "Modified",
            _ => continue,
        };
        let path = line[2..].trim().to_string();
        if !path.is_empty() {
            changes.push(ContainerFsChange {
                kind: kind.to_string(),
                path,
            });
        }
    }
    log_docker_operation(
        "get_container_diff",
        true,
        Some(&format!("Got {} changes for container {id}", changes.len())),
    );
    Ok(changes)
}

fn convert_container_stats(stats: Stats) -> ContainerStatsData {
    ContainerStatsData {
        id: stats.id,
        name: stats.name,
        read: stats.read,
        preread: stats.preread,
        pids_stats: Some(serde_json::to_value(stats.pids_stats).unwrap_or_default()),
        blkio_stats: Some(serde_json::to_value(&stats.blkio_stats).unwrap_or_default()),
        num_procs: stats.num_procs,
        storage_stats: Some(serde_json::to_value(stats.storage_stats).unwrap_or_default()),
        cpu_stats: Some(serde_json::to_value(&stats.cpu_stats).unwrap_or_default()),
        precpu_stats: Some(serde_json::to_value(&stats.precpu_stats).unwrap_or_default()),
        memory_stats: Some(serde_json::to_value(stats.memory_stats).unwrap_or_default()),
        networks: stats.networks.map(|networks| {
            networks
                .into_iter()
                .map(|(k, v)| (k, serde_json::to_value(v).unwrap_or_default()))
                .collect()
        }),
    }
}
