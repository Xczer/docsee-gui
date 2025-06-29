use crate::docker::client::DOCKER_CLIENT;
use crate::docker::streaming::STREAM_MANAGER;
use crate::utils::{log_docker_operation, DockerError, Result};
use bollard::container::AttachContainerOptions;
use bollard::exec::{CreateExecOptions, ResizeExecOptions, StartExecResults};
use futures_util::StreamExt;
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tauri::Emitter;
use tokio::io::AsyncWriteExt;
use tokio::sync::{mpsc, Mutex};

static SESSION_COUNTER: AtomicU64 = AtomicU64::new(1);

fn generate_session_id(container_id: &str) -> String {
    let counter = SESSION_COUNTER.fetch_add(1, Ordering::SeqCst);
    let short_id = &container_id[..container_id.len().min(12)];
    format!("pty-{}-{}", short_id, counter)
}

#[derive(Debug)]
pub struct PtySession {
    pub exec_id: Option<String>,
    pub stdin_tx: mpsc::Sender<Vec<u8>>,
    pub _container_id: String,
}

lazy_static! {
    pub static ref PTY_SESSIONS: Arc<Mutex<HashMap<String, PtySession>>> =
        Arc::new(Mutex::new(HashMap::new()));
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PtyOutputPayload {
    pub session_id: String,
    pub data: Vec<u8>,
}

pub async fn start_pty_session(
    app: tauri::AppHandle,
    container_id: &str,
    shell: &str,
) -> Result<String> {
    let client = DOCKER_CLIENT.get_client().await?;
    let session_id = generate_session_id(container_id);

    // tty true zaroori hai warna shell interactive nahi banega
    let exec_options = CreateExecOptions {
        attach_stdin: Some(true),
        attach_stdout: Some(true),
        attach_stderr: Some(true),
        tty: Some(true),
        cmd: Some(vec![shell.to_string()]),
        ..Default::default()
    };

    let exec_created = client
        .create_exec(container_id, exec_options)
        .await
        .map_err(|e| {
            if e.to_string().contains("404") {
                DockerError::ContainerNotFound {
                    id: container_id.to_string(),
                }
            } else {
                DockerError::Connection(e)
            }
        })?;

    let exec_id = exec_created.id.clone();

    // None = attached mode
    let exec_result = client
        .start_exec(&exec_id, None)
        .await
        .map_err(DockerError::Connection)?;

    match exec_result {
        StartExecResults::Attached {
            mut output,
            mut input,
        } => {
            // frontend se aane wale keystrokes isi channel se input pe jaate hain
            let (stdin_tx, mut stdin_rx) = mpsc::channel::<Vec<u8>>(256);

            let stdin_session_id = session_id.clone();
            tokio::spawn(async move {
                while let Some(data) = stdin_rx.recv().await {
                    if input.write_all(&data).await.is_err() {
                        tracing::error!("PTY stdin write failed for session {}", stdin_session_id);
                        break;
                    }
                    if input.flush().await.is_err() {
                        break;
                    }
                }
            });

            let session = PtySession {
                exec_id: Some(exec_id.clone()),
                stdin_tx,
                _container_id: container_id.to_string(),
            };

            {
                let mut sessions = PTY_SESSIONS.lock().await;
                sessions.insert(session_id.clone(), session);
            }

            let output_session_id = session_id.clone();
            let event_name = format!("pty-output-{}", session_id);
            let handle = tokio::spawn(async move {
                while let Some(result) = output.next().await {
                    match result {
                        Ok(chunk) => {
                            let bytes = chunk.into_bytes().to_vec();
                            let payload = PtyOutputPayload {
                                session_id: output_session_id.clone(),
                                data: bytes,
                            };
                            if app.emit(&event_name, &payload).is_err() {
                                break;
                            }
                        }
                        Err(e) => {
                            tracing::error!(
                                "PTY output error for session {}: {}",
                                output_session_id,
                                e
                            );
                            break;
                        }
                    }
                }
                // stream khatam = shell exit ho gaya, session map se hata do
                let mut sessions = PTY_SESSIONS.lock().await;
                sessions.remove(&output_session_id);
            });

            let stream_key = format!("pty-{}", session_id);
            STREAM_MANAGER.start_stream(stream_key, handle).await;

            log_docker_operation(
                "start_pty_session",
                true,
                Some(&format!(
                    "Started PTY session {} for container {} with shell {}",
                    session_id, container_id, shell
                )),
            );

            Ok(session_id)
        }
        StartExecResults::Detached => Err(DockerError::OperationFailed {
            message: "Exec started in detached mode, expected attached".to_string(),
        }),
    }
}

pub async fn write_pty_input(session_id: &str, data: Vec<u8>) -> Result<()> {
    let sessions = PTY_SESSIONS.lock().await;
    let session = sessions
        .get(session_id)
        .ok_or_else(|| DockerError::OperationFailed {
            message: format!("PTY session not found: {}", session_id),
        })?;

    session
        .stdin_tx
        .send(data)
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to write to PTY stdin: {}", e),
        })?;

    Ok(())
}

pub async fn resize_pty(session_id: &str, cols: u16, rows: u16) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    let exec_id = {
        let sessions = PTY_SESSIONS.lock().await;
        let session = sessions
            .get(session_id)
            .ok_or_else(|| DockerError::OperationFailed {
                message: format!("PTY session not found: {}", session_id),
            })?;
        session.exec_id.clone()
    };

    if let Some(exec_id) = exec_id {
        let resize_options = ResizeExecOptions {
            width: cols,
            height: rows,
        };

        client
            .resize_exec(&exec_id, resize_options)
            .await
            .map_err(DockerError::Connection)?;
    }

    Ok(())
}

pub async fn stop_pty_session(session_id: &str) -> Result<()> {
    // map se hatane pe stdin sender drop hota hai, channel band, writer task apne aap ruk jaata hai
    {
        let mut sessions = PTY_SESSIONS.lock().await;
        sessions.remove(session_id);
    }

    let stream_key = format!("pty-{}", session_id);
    STREAM_MANAGER.stop_stream(&stream_key).await;

    log_docker_operation(
        "stop_pty_session",
        true,
        Some(&format!("Stopped PTY session {}", session_id)),
    );

    Ok(())
}

pub async fn attach_container(app: tauri::AppHandle, container_id: &str) -> Result<String> {
    let client = DOCKER_CLIENT.get_client().await?;
    let session_id = generate_session_id(container_id);

    let attach_options = Some(AttachContainerOptions::<String> {
        stdin: Some(true),
        stdout: Some(true),
        stderr: Some(true),
        stream: Some(true),
        ..Default::default()
    });

    let attach_result = client
        .attach_container(container_id, attach_options)
        .await
        .map_err(|e| {
            if e.to_string().contains("404") {
                DockerError::ContainerNotFound {
                    id: container_id.to_string(),
                }
            } else {
                DockerError::Connection(e)
            }
        })?;

    let mut output = attach_result.output;
    let mut input = attach_result.input;

    let (stdin_tx, mut stdin_rx) = mpsc::channel::<Vec<u8>>(256);

    let stdin_session_id = session_id.clone();
    tokio::spawn(async move {
        while let Some(data) = stdin_rx.recv().await {
            if input.write_all(&data).await.is_err() {
                tracing::error!("Attach stdin write failed for session {}", stdin_session_id);
                break;
            }
            if input.flush().await.is_err() {
                break;
            }
        }
    });

    // attach mode mein exec_id nahi hota, isliye None
    let session = PtySession {
        exec_id: None,
        stdin_tx,
        _container_id: container_id.to_string(),
    };

    {
        let mut sessions = PTY_SESSIONS.lock().await;
        sessions.insert(session_id.clone(), session);
    }

    let output_session_id = session_id.clone();
    let event_name = format!("pty-output-{}", session_id);
    let handle = tokio::spawn(async move {
        while let Some(result) = output.next().await {
            match result {
                Ok(chunk) => {
                    let bytes = chunk.into_bytes().to_vec();
                    let payload = PtyOutputPayload {
                        session_id: output_session_id.clone(),
                        data: bytes,
                    };
                    if app.emit(&event_name, &payload).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!(
                        "Attach output error for session {}: {}",
                        output_session_id,
                        e
                    );
                    break;
                }
            }
        }
        let mut sessions = PTY_SESSIONS.lock().await;
        sessions.remove(&output_session_id);
    });

    let stream_key = format!("pty-{}", session_id);
    STREAM_MANAGER.start_stream(stream_key, handle).await;

    log_docker_operation(
        "attach_container",
        true,
        Some(&format!(
            "Attached to container {} with session {}",
            container_id, session_id
        )),
    );

    Ok(session_id)
}

pub async fn detach_container(session_id: &str) -> Result<()> {
    stop_pty_session(session_id).await
}

// ============================================================
// Session Recording (Asciicast v2)
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingEntry {
    pub timestamp: f64,
    pub data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingInfo {
    pub id: String,
    pub container_id: String,
    pub container_name: String,
    pub created_at: String,
    pub duration_secs: f64,
    pub event_count: usize,
    pub file_path: String,
}

// chal rahi recordings memory mein, session_id se keyed. stop pe file likh dete hain
lazy_static::lazy_static! {
    static ref RECORDINGS: Arc<Mutex<HashMap<String, (std::time::Instant, Vec<RecordingEntry>)>>> =
        Arc::new(Mutex::new(HashMap::new()));
}

pub async fn start_recording(session_id: &str) -> Result<()> {
    let mut recs = RECORDINGS.lock().await;
    recs.insert(
        session_id.to_string(),
        (std::time::Instant::now(), Vec::new()),
    );
    log_docker_operation(
        "start_recording",
        true,
        Some(&format!("Started recording for session {session_id}")),
    );
    Ok(())
}

#[allow(dead_code)]
pub async fn record_output(session_id: &str, data: &[u8]) {
    let mut recs = RECORDINGS.lock().await;
    if let Some((start, entries)) = recs.get_mut(session_id) {
        let elapsed = start.elapsed().as_secs_f64();
        let text = String::from_utf8_lossy(data).to_string();
        entries.push(RecordingEntry {
            timestamp: elapsed,
            data: text,
        });
    }
}

pub async fn stop_recording(session_id: &str, container_name: &str) -> Result<RecordingInfo> {
    let mut recs = RECORDINGS.lock().await;
    let Some((start, entries)) = recs.remove(session_id) else {
        return Err(DockerError::OperationFailed {
            message: format!("No active recording for session {session_id}"),
        });
    };
    let duration = start.elapsed().as_secs_f64();
    let event_count = entries.len();

    // asciicast v2 - pehli line header, baaki har line ek [time, "o", data] event
    let header = serde_json::json!({
        "version": 2,
        "width": 220,
        "height": 50,
        "timestamp": chrono::Utc::now().timestamp(),
        "title": format!("DocSee — {container_name}"),
        "env": { "TERM": "xterm-256color" }
    });

    let mut cast = format!("{}\n", header);
    for entry in &entries {
        let line = serde_json::json!([entry.timestamp, "o", entry.data]);
        cast.push_str(&format!("{line}\n"));
    }

    let dir = recordings_dir()?;
    let id = format!(
        "{}-{}",
        &session_id[..session_id.len().min(20)],
        chrono::Utc::now().timestamp()
    );
    let file_path = dir.join(format!("{id}.cast"));
    std::fs::write(&file_path, &cast).map_err(DockerError::Io)?;

    let created_at = chrono::Utc::now().to_rfc3339();
    let file_path_str = file_path.to_string_lossy().to_string();

    // saath mein ek .json sidecar rakhte hain taaki list karte waqt .cast parse na karna pade
    let meta = serde_json::json!({
        "id": id,
        "container_id": session_id,
        "container_name": container_name,
        "created_at": created_at,
        "duration_secs": duration,
        "event_count": event_count
    });
    let meta_path = dir.join(format!("{id}.json"));
    let _ = std::fs::write(meta_path, meta.to_string());

    log_docker_operation(
        "stop_recording",
        true,
        Some(&format!(
            "Saved recording {id}: {event_count} events, {duration:.1}s"
        )),
    );

    Ok(RecordingInfo {
        id,
        container_id: session_id.to_string(),
        container_name: container_name.to_string(),
        created_at,
        duration_secs: duration,
        event_count,
        file_path: file_path_str,
    })
}

pub async fn list_recordings() -> Result<Vec<RecordingInfo>> {
    let dir = recordings_dir()?;
    let mut infos = Vec::new();

    let entries = match std::fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return Ok(vec![]),
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                let get_str = |k: &str| {
                    val.get(k)
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string()
                };
                let cast_path = path.with_extension("cast");
                if !cast_path.exists() {
                    continue;
                }
                infos.push(RecordingInfo {
                    id: get_str("id"),
                    container_id: get_str("container_id"),
                    container_name: get_str("container_name"),
                    created_at: get_str("created_at"),
                    duration_secs: val
                        .get("duration_secs")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.0),
                    event_count: val.get("event_count").and_then(|v| v.as_u64()).unwrap_or(0)
                        as usize,
                    file_path: cast_path.to_string_lossy().to_string(),
                });
            }
        }
    }

    infos.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(infos)
}

pub async fn get_recording(id: &str) -> Result<Vec<RecordingEntry>> {
    let dir = recordings_dir()?;
    let path = dir.join(format!("{id}.cast"));
    let content = std::fs::read_to_string(&path).map_err(DockerError::Io)?;

    let mut entries = Vec::new();
    let mut lines = content.lines();
    lines.next(); // skip header line

    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Ok(arr) = serde_json::from_str::<serde_json::Value>(line) {
            if let (Some(ts), Some(data)) = (
                arr.get(0).and_then(|v| v.as_f64()),
                arr.get(2).and_then(|v| v.as_str()),
            ) {
                entries.push(RecordingEntry {
                    timestamp: ts,
                    data: data.to_string(),
                });
            }
        }
    }
    Ok(entries)
}

pub async fn delete_recording(id: &str) -> Result<()> {
    let dir = recordings_dir()?;
    let cast = dir.join(format!("{id}.cast"));
    let meta = dir.join(format!("{id}.json"));
    if cast.exists() {
        std::fs::remove_file(cast).map_err(DockerError::Io)?;
    }
    if meta.exists() {
        std::fs::remove_file(meta).map_err(DockerError::Io)?;
    }
    Ok(())
}

fn recordings_dir() -> Result<std::path::PathBuf> {
    let home = std::env::var("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("/tmp"));
    let dir = home
        .join(".local")
        .join("share")
        .join("docsee")
        .join("recordings");
    std::fs::create_dir_all(&dir).map_err(DockerError::Io)?;
    Ok(dir)
}
