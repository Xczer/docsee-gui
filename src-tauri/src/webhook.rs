use crate::docker::compose::{compose_down, compose_up};
use crate::docker::containers::{restart_container, start_container, stop_container};
use crate::docker::images::pull_image;
use crate::utils::{DockerError, Result};
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookConfig {
    pub enabled: bool,
    pub port: u16,
    pub api_key: String,
}

impl Default for WebhookConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 9200,
            api_key: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookStatus {
    pub running: bool,
    pub port: u16,
    pub address: String,
}

struct WebhookState {
    config: WebhookConfig,
    shutdown_tx: Option<tokio::sync::broadcast::Sender<()>>,
}

lazy_static! {
    static ref WEBHOOK_STATE: Arc<Mutex<WebhookState>> = Arc::new(Mutex::new(WebhookState {
        config: WebhookConfig::default(),
        shutdown_tx: None,
    }));
}

pub async fn start_webhook_server(config: WebhookConfig) -> Result<WebhookStatus> {
    let mut state = WEBHOOK_STATE.lock().await;

    // kill old server first if one is already up
    if let Some(tx) = state.shutdown_tx.take() {
        let _ = tx.send(());
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }

    let addr = format!("127.0.0.1:{}", config.port);
    let listener = TcpListener::bind(&addr)
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to bind webhook server on {addr}: {e}"),
        })?;

    let (shutdown_tx, _) = tokio::sync::broadcast::channel::<()>(1);
    let shutdown_rx_clone = shutdown_tx.subscribe();
    let api_key = config.api_key.clone();
    let port = config.port;

    tokio::spawn(async move {
        run_server(listener, api_key, shutdown_rx_clone).await;
    });

    state.config = config;
    state.shutdown_tx = Some(shutdown_tx);

    Ok(WebhookStatus {
        running: true,
        port,
        address: format!("http://127.0.0.1:{port}"),
    })
}

pub async fn stop_webhook_server() -> Result<()> {
    let mut state = WEBHOOK_STATE.lock().await;
    if let Some(tx) = state.shutdown_tx.take() {
        let _ = tx.send(());
    }
    Ok(())
}

pub async fn get_webhook_status() -> WebhookStatus {
    let state = WEBHOOK_STATE.lock().await;
    let running = state.shutdown_tx.is_some();
    WebhookStatus {
        running,
        port: state.config.port,
        address: format!("http://127.0.0.1:{}", state.config.port),
    }
}

async fn run_server(
    listener: TcpListener,
    api_key: String,
    mut shutdown_rx: tokio::sync::broadcast::Receiver<()>,
) {
    loop {
        tokio::select! {
            accept_result = listener.accept() => {
                match accept_result {
                    Ok((stream, _)) => {
                        let key = api_key.clone();
                        tokio::spawn(async move {
                            if let Err(e) = handle_connection(stream, key).await {
                                tracing::error!("Webhook connection error: {e}");
                            }
                        });
                    }
                    Err(e) => {
                        tracing::error!("Webhook accept error: {e}");
                        break;
                    }
                }
            }
            _ = shutdown_rx.recv() => {
                break;
            }
        }
    }
}

async fn handle_connection(
    mut stream: tokio::net::TcpStream,
    api_key: String,
) -> std::result::Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut buf = vec![0u8; 4096];
    let n = stream.read(&mut buf).await?;
    let request = String::from_utf8_lossy(&buf[..n]);

    let mut lines = request.lines();
    let request_line = lines.next().unwrap_or("");
    let parts: Vec<&str> = request_line.splitn(3, ' ').collect();
    if parts.len() < 2 {
        respond(
            &mut stream,
            400,
            "Bad Request",
            r#"{"error":"bad request"}"#,
        )
        .await?;
        return Ok(());
    }
    let method = parts[0];
    let path = parts[1];

    // only check the key if user actually set one
    if !api_key.is_empty() {
        let has_key = request
            .lines()
            .any(|l| l.to_lowercase().starts_with("x-api-key:") && l[10..].trim() == api_key);
        if !has_key {
            respond(
                &mut stream,
                401,
                "Unauthorized",
                r#"{"error":"invalid api key"}"#,
            )
            .await?;
            return Ok(());
        }
    }

    // body starts after the blank line, handle both \r\n and plain \n
    let body = if let Some(pos) = request.find("\r\n\r\n") {
        request[pos + 4..].trim().to_string()
    } else if let Some(pos) = request.find("\n\n") {
        request[pos + 2..].trim().to_string()
    } else {
        String::new()
    };

    let response = route(method, path, &body).await;
    let (status_code, status_text, body) = match response {
        Ok(msg) => (200u16, "OK", format!(r#"{{"ok":true,"message":"{msg}"}}"#)),
        Err(e) => (
            500u16,
            "Internal Server Error",
            format!(
                r#"{{"ok":false,"error":"{}"}}"#,
                e.to_string().replace('"', "'")
            ),
        ),
    };

    respond(&mut stream, status_code, status_text, &body).await?;
    Ok(())
}

async fn route(
    method: &str,
    path: &str,
    body: &str,
) -> std::result::Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // GET /api/health
    if method == "GET" && path == "/api/health" {
        return Ok("DocSee webhook API is running".to_string());
    }

    if method != "POST" {
        return Err("method not allowed".into());
    }

    let segments: Vec<&str> = path.trim_start_matches('/').split('/').collect();

    match segments.as_slice() {
        // POST /api/containers/{id}/start
        ["api", "containers", id, "start"] => {
            start_container(id)
                .await
                .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> {
                    e.to_string().into()
                })?;
            Ok(format!("Container {id} started"))
        }
        // POST /api/containers/{id}/stop
        ["api", "containers", id, "stop"] => {
            stop_container(id, None).await.map_err(
                |e| -> Box<dyn std::error::Error + Send + Sync> { e.to_string().into() },
            )?;
            Ok(format!("Container {id} stopped"))
        }
        // POST /api/containers/{id}/restart
        ["api", "containers", id, "restart"] => {
            restart_container(id, None).await.map_err(
                |e| -> Box<dyn std::error::Error + Send + Sync> { e.to_string().into() },
            )?;
            Ok(format!("Container {id} restarted"))
        }
        // POST /api/images/pull  body: {"image":"nginx","tag":"latest"}
        ["api", "images", "pull"] => {
            #[derive(serde::Deserialize)]
            struct PullBody {
                image: String,
                tag: Option<String>,
            }
            let pb: PullBody = serde_json::from_str(body).map_err(
                |e| -> Box<dyn std::error::Error + Send + Sync> {
                    format!("invalid body: {e}").into()
                },
            )?;
            let tag_str = pb.tag.clone().unwrap_or_else(|| "latest".to_string());
            pull_image(&pb.image, pb.tag.as_deref()).await.map_err(
                |e| -> Box<dyn std::error::Error + Send + Sync> { e.to_string().into() },
            )?;
            Ok(format!("Image {}:{} pulled", pb.image, tag_str))
        }
        // POST /api/compose/{name}/up
        ["api", "compose", name, "up"] => {
            compose_up(name, None, None).await.map_err(
                |e| -> Box<dyn std::error::Error + Send + Sync> { e.to_string().into() },
            )?;
            Ok(format!("Compose project {name} started"))
        }
        // POST /api/compose/{name}/down
        ["api", "compose", name, "down"] => {
            compose_down(name, false).await.map_err(
                |e| -> Box<dyn std::error::Error + Send + Sync> { e.to_string().into() },
            )?;
            Ok(format!("Compose project {name} stopped"))
        }
        _ => Err(format!("unknown endpoint: {path}").into()),
    }
}

async fn respond(
    stream: &mut tokio::net::TcpStream,
    status: u16,
    status_text: &str,
    body: &str,
) -> std::result::Result<(), std::io::Error> {
    let response = format!(
        "HTTP/1.1 {status} {status_text}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes()).await?;
    stream.flush().await?;
    Ok(())
}
