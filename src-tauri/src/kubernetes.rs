use crate::utils::{DockerError, Result};
use serde::{Deserialize, Serialize};
use tokio::process::Command as TokioCommand;

// --- Data Structures ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct K8sContext {
    pub name: String,
    pub cluster: String,
    pub user: String,
    pub namespace: Option<String>,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct K8sNamespace {
    pub name: String,
    pub status: String,
    pub labels: std::collections::HashMap<String, String>,
    pub creation_timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct K8sPod {
    pub name: String,
    pub namespace: String,
    pub status: String,
    pub ready: String,
    pub restarts: i64,
    pub age: String,
    pub node: String,
    pub ip: String,
    pub containers: Vec<K8sPodContainer>,
    pub creation_timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct K8sPodContainer {
    pub name: String,
    pub image: String,
    pub ready: bool,
    pub restart_count: i64,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct K8sDeployment {
    pub name: String,
    pub namespace: String,
    pub replicas: i32,
    pub ready_replicas: i32,
    pub available_replicas: i32,
    pub unavailable_replicas: i32,
    pub strategy: String,
    pub age: String,
    pub creation_timestamp: String,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct K8sService {
    pub name: String,
    pub namespace: String,
    pub service_type: String,
    pub cluster_ip: String,
    pub external_ip: String,
    pub ports: Vec<K8sServicePort>,
    pub age: String,
    pub creation_timestamp: String,
    pub selector: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct K8sServicePort {
    pub name: Option<String>,
    pub port: i32,
    pub target_port: String,
    pub protocol: String,
    pub node_port: Option<i32>,
}

// --- Helper Functions ---

fn k8s_error(msg: impl Into<String>) -> DockerError {
    DockerError::OperationFailed {
        message: msg.into(),
    }
}

async fn run_kubectl(args: &[&str]) -> Result<String> {
    let output = TokioCommand::new("kubectl")
        .args(args)
        .output()
        .await
        .map_err(|e| k8s_error(format!("Failed to execute kubectl: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(k8s_error(format!("kubectl error: {}", stderr.trim())));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn compute_age(creation_timestamp: &str) -> String {
    if let Ok(created) = chrono::DateTime::parse_from_rfc3339(creation_timestamp) {
        let duration = chrono::Utc::now().signed_duration_since(created);
        if duration.num_days() > 0 {
            format!("{}d", duration.num_days())
        } else if duration.num_hours() > 0 {
            format!("{}h", duration.num_hours())
        } else if duration.num_minutes() > 0 {
            format!("{}m", duration.num_minutes())
        } else {
            format!("{}s", duration.num_seconds())
        }
    } else {
        "unknown".to_string()
    }
}

// --- Public API Functions ---

pub async fn check_kubectl_available() -> Result<bool> {
    let result = TokioCommand::new("kubectl")
        .args(["version", "--client", "-o", "json"])
        .output()
        .await;

    match result {
        Ok(output) => Ok(output.status.success()),
        Err(_) => Ok(false),
    }
}

pub async fn get_k8s_contexts() -> Result<Vec<K8sContext>> {
    let output = run_kubectl(&["config", "view", "-o", "json"]).await?;
    let config: serde_json::Value = serde_json::from_str(&output)
        .map_err(|e| k8s_error(format!("Failed to parse config: {}", e)))?;

    let current_context = config["current-context"].as_str().unwrap_or("").to_string();

    let contexts = config["contexts"]
        .as_array()
        .ok_or_else(|| k8s_error("No contexts found in kubeconfig"))?;

    let mut result = Vec::new();
    for ctx in contexts {
        let name = ctx["name"].as_str().unwrap_or("").to_string();
        let context_obj = &ctx["context"];
        result.push(K8sContext {
            is_current: name == current_context,
            name,
            cluster: context_obj["cluster"].as_str().unwrap_or("").to_string(),
            user: context_obj["user"].as_str().unwrap_or("").to_string(),
            namespace: context_obj["namespace"].as_str().map(|s| s.to_string()),
        });
    }

    Ok(result)
}

pub async fn switch_k8s_context(name: &str) -> Result<String> {
    let output = run_kubectl(&["config", "use-context", name]).await?;
    Ok(output.trim().to_string())
}

pub async fn get_namespaces() -> Result<Vec<K8sNamespace>> {
    let output = run_kubectl(&["get", "namespaces", "-o", "json"]).await?;
    let parsed: serde_json::Value = serde_json::from_str(&output)
        .map_err(|e| k8s_error(format!("Failed to parse namespaces: {}", e)))?;

    let items = parsed["items"]
        .as_array()
        .ok_or_else(|| k8s_error("No items in namespace response"))?;

    let mut result = Vec::new();
    for item in items {
        let metadata = &item["metadata"];
        let creation = metadata["creationTimestamp"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let labels = metadata["labels"]
            .as_object()
            .map(|m| {
                m.iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                    .collect()
            })
            .unwrap_or_default();

        result.push(K8sNamespace {
            name: metadata["name"].as_str().unwrap_or("").to_string(),
            status: item["status"]["phase"]
                .as_str()
                .unwrap_or("Unknown")
                .to_string(),
            labels,
            creation_timestamp: creation,
        });
    }

    Ok(result)
}

pub async fn get_pods(namespace: &str) -> Result<Vec<K8sPod>> {
    let output = run_kubectl(&["get", "pods", "-n", namespace, "-o", "json"]).await?;
    let parsed: serde_json::Value = serde_json::from_str(&output)
        .map_err(|e| k8s_error(format!("Failed to parse pods: {}", e)))?;

    let items = parsed["items"]
        .as_array()
        .ok_or_else(|| k8s_error("No items in pods response"))?;

    let mut result = Vec::new();
    for item in items {
        let metadata = &item["metadata"];
        let spec = &item["spec"];
        let status = &item["status"];
        let creation = metadata["creationTimestamp"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let container_statuses = status["containerStatuses"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let mut containers = Vec::new();
        let mut total_restarts: i64 = 0;
        let mut ready_count = 0;
        let total_containers = container_statuses.len();

        for cs in &container_statuses {
            let restart_count = cs["restartCount"].as_i64().unwrap_or(0);
            total_restarts += restart_count;
            let is_ready = cs["ready"].as_bool().unwrap_or(false);
            if is_ready {
                ready_count += 1;
            }

            // state is a nested object (running/waiting/terminated), pull the reason out
            let state_str = if cs["state"]["running"].is_object() {
                "running".to_string()
            } else if cs["state"]["waiting"].is_object() {
                cs["state"]["waiting"]["reason"]
                    .as_str()
                    .unwrap_or("Waiting")
                    .to_string()
            } else if cs["state"]["terminated"].is_object() {
                cs["state"]["terminated"]["reason"]
                    .as_str()
                    .unwrap_or("Terminated")
                    .to_string()
            } else {
                "Unknown".to_string()
            };

            containers.push(K8sPodContainer {
                name: cs["name"].as_str().unwrap_or("").to_string(),
                image: cs["image"].as_str().unwrap_or("").to_string(),
                ready: is_ready,
                restart_count,
                state: state_str,
            });
        }

        // pending pod has empty status, fall back to the spec container list
        if containers.is_empty() {
            if let Some(spec_containers) = spec["containers"].as_array() {
                for sc in spec_containers {
                    containers.push(K8sPodContainer {
                        name: sc["name"].as_str().unwrap_or("").to_string(),
                        image: sc["image"].as_str().unwrap_or("").to_string(),
                        ready: false,
                        restart_count: 0,
                        state: "Pending".to_string(),
                    });
                }
            }
        }

        let pod_phase = status["phase"].as_str().unwrap_or("Unknown").to_string();

        result.push(K8sPod {
            name: metadata["name"].as_str().unwrap_or("").to_string(),
            namespace: metadata["namespace"].as_str().unwrap_or("").to_string(),
            status: pod_phase,
            ready: format!("{}/{}", ready_count, total_containers.max(containers.len())),
            restarts: total_restarts,
            age: compute_age(&creation),
            node: spec["nodeName"].as_str().unwrap_or("").to_string(),
            ip: status["podIP"].as_str().unwrap_or("").to_string(),
            containers,
            creation_timestamp: creation,
        });
    }

    Ok(result)
}

pub async fn get_pod_logs(
    namespace: &str,
    pod: &str,
    container: Option<&str>,
    tail: Option<u32>,
) -> Result<String> {
    let mut args = vec!["logs", "-n", namespace, pod];

    let container_str;
    if let Some(c) = container {
        args.push("-c");
        container_str = c.to_string();
        args.push(&container_str);
    }

    let tail_str;
    if let Some(t) = tail {
        args.push("--tail");
        tail_str = t.to_string();
        args.push(&tail_str);
    }

    let output = run_kubectl(&args).await?;
    Ok(output)
}

pub async fn describe_resource(namespace: &str, resource_type: &str, name: &str) -> Result<String> {
    let output = run_kubectl(&["describe", resource_type, name, "-n", namespace]).await?;
    Ok(output)
}

pub async fn get_deployments(namespace: &str) -> Result<Vec<K8sDeployment>> {
    let output = run_kubectl(&["get", "deployments", "-n", namespace, "-o", "json"]).await?;
    let parsed: serde_json::Value = serde_json::from_str(&output)
        .map_err(|e| k8s_error(format!("Failed to parse deployments: {}", e)))?;

    let items = parsed["items"]
        .as_array()
        .ok_or_else(|| k8s_error("No items in deployments response"))?;

    let mut result = Vec::new();
    for item in items {
        let metadata = &item["metadata"];
        let spec = &item["spec"];
        let status = &item["status"];
        let creation = metadata["creationTimestamp"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let labels = metadata["labels"]
            .as_object()
            .map(|m| {
                m.iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let strategy = spec["strategy"]["type"]
            .as_str()
            .unwrap_or("RollingUpdate")
            .to_string();

        result.push(K8sDeployment {
            name: metadata["name"].as_str().unwrap_or("").to_string(),
            namespace: metadata["namespace"].as_str().unwrap_or("").to_string(),
            replicas: spec["replicas"].as_i64().unwrap_or(0) as i32,
            ready_replicas: status["readyReplicas"].as_i64().unwrap_or(0) as i32,
            available_replicas: status["availableReplicas"].as_i64().unwrap_or(0) as i32,
            unavailable_replicas: status["unavailableReplicas"].as_i64().unwrap_or(0) as i32,
            strategy,
            age: compute_age(&creation),
            creation_timestamp: creation,
            labels,
        });
    }

    Ok(result)
}

pub async fn get_services(namespace: &str) -> Result<Vec<K8sService>> {
    let output = run_kubectl(&["get", "services", "-n", namespace, "-o", "json"]).await?;
    let parsed: serde_json::Value = serde_json::from_str(&output)
        .map_err(|e| k8s_error(format!("Failed to parse services: {}", e)))?;

    let items = parsed["items"]
        .as_array()
        .ok_or_else(|| k8s_error("No items in services response"))?;

    let mut result = Vec::new();
    for item in items {
        let metadata = &item["metadata"];
        let spec = &item["spec"];
        let creation = metadata["creationTimestamp"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let selector = spec["selector"]
            .as_object()
            .map(|m| {
                m.iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let ports_arr = spec["ports"].as_array().cloned().unwrap_or_default();
        let mut ports = Vec::new();
        for p in &ports_arr {
            // targetPort can be a number or a named string, handle both
            let target_port = if let Some(n) = p["targetPort"].as_i64() {
                n.to_string()
            } else {
                p["targetPort"].as_str().unwrap_or("").to_string()
            };

            ports.push(K8sServicePort {
                name: p["name"].as_str().map(|s| s.to_string()),
                port: p["port"].as_i64().unwrap_or(0) as i32,
                target_port,
                protocol: p["protocol"].as_str().unwrap_or("TCP").to_string(),
                node_port: p["nodePort"].as_i64().map(|n| n as i32),
            });
        }

        // prefer loadbalancer ingress, else fall back to spec externalIPs
        let external_ip =
            if let Some(ingress) = item["status"]["loadBalancer"]["ingress"].as_array() {
                ingress
                    .iter()
                    .filter_map(|i| i["ip"].as_str().or_else(|| i["hostname"].as_str()))
                    .collect::<Vec<_>>()
                    .join(", ")
            } else if let Some(external_ips) = spec["externalIPs"].as_array() {
                external_ips
                    .iter()
                    .filter_map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                String::new()
            };

        result.push(K8sService {
            name: metadata["name"].as_str().unwrap_or("").to_string(),
            namespace: metadata["namespace"].as_str().unwrap_or("").to_string(),
            service_type: spec["type"].as_str().unwrap_or("ClusterIP").to_string(),
            cluster_ip: spec["clusterIP"].as_str().unwrap_or("").to_string(),
            external_ip,
            ports,
            age: compute_age(&creation),
            creation_timestamp: creation,
            selector,
        });
    }

    Ok(result)
}

pub async fn delete_resource(namespace: &str, resource_type: &str, name: &str) -> Result<String> {
    let output = run_kubectl(&["delete", resource_type, name, "-n", namespace]).await?;
    Ok(output.trim().to_string())
}

pub async fn scale_deployment(namespace: &str, name: &str, replicas: u32) -> Result<String> {
    let replicas_arg = format!("--replicas={}", replicas);
    let output =
        run_kubectl(&["scale", "deployment", name, "-n", namespace, &replicas_arg]).await?;
    Ok(output.trim().to_string())
}

pub async fn restart_deployment(namespace: &str, name: &str) -> Result<String> {
    let output = run_kubectl(&["rollout", "restart", "deployment", name, "-n", namespace]).await?;
    Ok(output.trim().to_string())
}

// --- K8s Exec (Pod Terminal) ---

use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tauri::Emitter;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{mpsc, Mutex};

static K8S_EXEC_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug)]
pub struct K8sExecSession {
    pub stdin_tx: mpsc::Sender<Vec<u8>>,
    pub kill_tx: mpsc::Sender<()>,
}

lazy_static! {
    pub static ref K8S_EXEC_SESSIONS: Arc<Mutex<HashMap<String, K8sExecSession>>> =
        Arc::new(Mutex::new(HashMap::new()));
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct K8sExecOutputPayload {
    pub session_id: String,
    pub data: Vec<u8>,
}

pub async fn start_k8s_exec(
    app: tauri::AppHandle,
    namespace: &str,
    pod: &str,
    container: Option<&str>,
    shell: &str,
) -> Result<String> {
    let counter = K8S_EXEC_COUNTER.fetch_add(1, Ordering::SeqCst);
    let session_id = format!("k8s-exec-{}-{}", &pod[..pod.len().min(12)], counter);

    let mut cmd = TokioCommand::new("kubectl");
    cmd.arg("exec").arg("-it").arg("-n").arg(namespace);

    if let Some(c) = container {
        cmd.arg("-c").arg(c);
    }

    cmd.arg(pod).arg("--").arg(shell);

    cmd.stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| k8s_error(format!("Failed to spawn kubectl exec: {}", e)))?;

    let child_stdin = child
        .stdin
        .take()
        .ok_or_else(|| k8s_error("Failed to capture stdin"))?;
    let child_stdout = child
        .stdout
        .take()
        .ok_or_else(|| k8s_error("Failed to capture stdout"))?;
    let child_stderr = child
        .stderr
        .take()
        .ok_or_else(|| k8s_error("Failed to capture stderr"))?;

    // frontend keystrokes -> kubectl stdin
    let (stdin_tx, mut stdin_rx) = mpsc::channel::<Vec<u8>>(256);

    // isse cleanup task ko bolenge ki process maar do
    let (kill_tx, mut kill_rx) = mpsc::channel::<()>(1);

    let stdin_session_id = session_id.clone();
    tokio::spawn(async move {
        let mut stdin = child_stdin;
        while let Some(data) = stdin_rx.recv().await {
            if stdin.write_all(&data).await.is_err() {
                tracing::error!(
                    "K8s exec stdin write failed for session {}",
                    stdin_session_id
                );
                break;
            }
            if stdin.flush().await.is_err() {
                break;
            }
        }
    });

    let session = K8sExecSession { stdin_tx, kill_tx };
    {
        let mut sessions = K8S_EXEC_SESSIONS.lock().await;
        sessions.insert(session_id.clone(), session);
    }

    // stdout aur stderr dono ka apna apna reader task, dono same event emit karte hain
    let stdout_session_id = session_id.clone();
    let stdout_event_name = format!("k8s-exec-output-{}", session_id);
    let app_stdout = app.clone();
    tokio::spawn(async move {
        let mut stdout = child_stdout;
        let mut buf = [0u8; 4096];
        loop {
            match stdout.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    let payload = K8sExecOutputPayload {
                        session_id: stdout_session_id.clone(),
                        data: buf[..n].to_vec(),
                    };
                    if app_stdout.emit(&stdout_event_name, &payload).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!(
                        "K8s exec stdout error for session {}: {}",
                        stdout_session_id,
                        e
                    );
                    break;
                }
            }
        }
    });

    let stderr_session_id = session_id.clone();
    let stderr_event_name = format!("k8s-exec-output-{}", session_id);
    let app_stderr = app.clone();
    tokio::spawn(async move {
        let mut stderr = child_stderr;
        let mut buf = [0u8; 4096];
        loop {
            match stderr.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => {
                    let payload = K8sExecOutputPayload {
                        session_id: stderr_session_id.clone(),
                        data: buf[..n].to_vec(),
                    };
                    if app_stderr.emit(&stderr_event_name, &payload).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!(
                        "K8s exec stderr error for session {}: {}",
                        stderr_session_id,
                        e
                    );
                    break;
                }
            }
        }
    });

    // ya to process khud khatam ho ya kill signal aaye, dono case mein session map se hatao
    let cleanup_session_id = session_id.clone();
    tokio::spawn(async move {
        tokio::select! {
            _ = child.wait() => {},
            _ = kill_rx.recv() => {
                let _ = child.kill().await;
            }
        }
        let mut sessions = K8S_EXEC_SESSIONS.lock().await;
        sessions.remove(&cleanup_session_id);
    });

    Ok(session_id)
}

pub async fn write_k8s_exec_input(session_id: &str, data: Vec<u8>) -> Result<()> {
    let sessions = K8S_EXEC_SESSIONS.lock().await;
    let session = sessions
        .get(session_id)
        .ok_or_else(|| DockerError::OperationFailed {
            message: format!("K8s exec session not found: {}", session_id),
        })?;

    session
        .stdin_tx
        .send(data)
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to write to K8s exec stdin: {}", e),
        })?;

    Ok(())
}

pub async fn stop_k8s_exec(session_id: &str) -> Result<()> {
    let session = {
        let mut sessions = K8S_EXEC_SESSIONS.lock().await;
        sessions.remove(session_id)
    };

    if let Some(session) = session {
        // kill signal bhejo, aur session drop hone pe stdin channel bhi band ho jayega
        let _ = session.kill_tx.send(()).await;
    }

    Ok(())
}
