use crate::utils::{log_docker_connection, DockerError, Result};
use bollard::Docker;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{error, info, warn};

pub struct DockerClient {
    client: Arc<Mutex<Option<Docker>>>,
}

impl DockerClient {
    pub fn new() -> Self {
        Self {
            client: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn connect(&self) -> Result<bool> {
        info!("Attempting to connect to Docker daemon...");
        let mut client_guard = self.client.lock().await;

        let docker_result = self.try_connect_methods().await;

        match docker_result {
            Ok(docker) => {
                info!("Docker client created, testing connection...");
                // client ban gaya matlab ye nahi ki daemon zinda hai, version() se confirm karo
                match docker.version().await {
                    Ok(version) => {
                        info!(
                            "Docker connection successful! Version: {:?}",
                            version.version
                        );
                        *client_guard = Some(docker);
                        log_docker_connection(true, None);
                        Ok(true)
                    }
                    Err(e) => {
                        error!("Docker version check failed: {}", e);
                        log_docker_connection(false, Some(&e.to_string()));
                        Err(DockerError::Connection(e))
                    }
                }
            }
            Err(e) => {
                error!("Failed to create Docker client: {}", e);
                log_docker_connection(false, Some(&e.to_string()));
                Err(e)
            }
        }
    }

    async fn try_connect_methods(&self) -> Result<Docker> {
        info!("Trying various Docker connection methods...");

        // unix socket - most common on linux/mac
        #[cfg(unix)]
        {
            info!("Trying Unix socket connection...");
            match Docker::connect_with_socket_defaults() {
                Ok(docker) => {
                    info!("Unix socket connection successful");
                    return Ok(docker);
                }
                Err(e) => {
                    warn!("Unix socket connection failed: {}", e);
                }
            }
        }

        // bollard's own defaults, it tries a bunch of things itself
        info!("Trying local defaults connection...");
        match Docker::connect_with_local_defaults() {
            Ok(docker) => {
                info!("Local defaults connection successful");
                return Ok(docker);
            }
            Err(e) => {
                warn!("Local defaults connection failed: {}", e);
            }
        }

        info!("Trying HTTP connection...");
        match Docker::connect_with_http_defaults() {
            Ok(docker) => {
                info!("HTTP connection successful");
                return Ok(docker);
            }
            Err(e) => {
                warn!("HTTP connection failed: {}", e);
            }
        }

        // last resort, try the known socket paths directly
        #[cfg(unix)]
        {
            let socket_paths = [
                "/var/run/docker.sock",
                "/run/docker.sock",
                "/run/user/1000/docker.sock", // rootless Docker
            ];

            for socket_path in &socket_paths {
                info!("Trying explicit socket path: {}", socket_path);
                match Docker::connect_with_socket(socket_path, 120, bollard::API_DEFAULT_VERSION) {
                    Ok(docker) => {
                        info!("Explicit socket connection successful: {}", socket_path);
                        return Ok(docker);
                    }
                    Err(e) => {
                        warn!(
                            "Explicit socket connection failed for {}: {}",
                            socket_path, e
                        );
                    }
                }
            }
        }

        // tcp - for docker machine / remote daemon setups
        let tcp_addresses = [
            "tcp://localhost:2375",
            "tcp://localhost:2376",
            "tcp://127.0.0.1:2375",
            "tcp://127.0.0.1:2376",
        ];

        for tcp_addr in &tcp_addresses {
            info!("Trying TCP connection: {}", tcp_addr);
            match Docker::connect_with_http(tcp_addr, 120, bollard::API_DEFAULT_VERSION) {
                Ok(docker) => {
                    info!("TCP connection successful: {}", tcp_addr);
                    return Ok(docker);
                }
                Err(e) => {
                    warn!("TCP connection failed for {}: {}", tcp_addr, e);
                }
            }
        }

        error!("All Docker connection methods failed");
        Err(DockerError::DaemonNotAvailable)
    }

    pub async fn disconnect(&self) {
        info!("Disconnecting from Docker daemon...");
        let mut client_guard = self.client.lock().await;
        *client_guard = None;
        info!("Docker client disconnected");
    }

    #[allow(dead_code)]
    pub async fn is_connected(&self) -> bool {
        let client_guard = self.client.lock().await;
        client_guard.is_some()
    }

    pub async fn get_client(&self) -> Result<Docker> {
        let client_guard = self.client.lock().await;
        match client_guard.as_ref() {
            Some(client) => Ok(client.clone()),
            None => {
                warn!("Docker client not connected");
                Err(DockerError::DaemonNotAvailable)
            }
        }
    }

    pub async fn test_connection(&self) -> Result<bool> {
        match self.get_client().await {
            Ok(client) => {
                info!("Testing Docker connection...");
                match client.version().await {
                    Ok(version) => {
                        info!(
                            "Docker connection test successful. Version: {:?}",
                            version.version
                        );
                        Ok(true)
                    }
                    Err(e) => {
                        warn!("Docker connection test failed: {}", e);
                        // daemon gaya, cached client ab bekaar hai to hata do
                        self.disconnect().await;
                        Err(DockerError::Connection(e))
                    }
                }
            }
            Err(_) => {
                info!("Docker client not connected");
                Ok(false)
            }
        }
    }
}

impl Default for DockerClient {
    fn default() -> Self {
        Self::new()
    }
}

// one global client shared everywhere
lazy_static::lazy_static! {
    pub static ref DOCKER_CLIENT: DockerClient = DockerClient::new();
}
