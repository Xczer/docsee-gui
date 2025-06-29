use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

lazy_static! {
    pub static ref STREAM_MANAGER: StreamManager = StreamManager::new();
}

pub struct StreamManager {
    streams: Arc<Mutex<HashMap<String, JoinHandle<()>>>>,
}

impl StreamManager {
    pub fn new() -> Self {
        Self {
            streams: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn start_stream(&self, key: String, handle: JoinHandle<()>) {
        let mut streams = self.streams.lock().await;
        if let Some(old) = streams.remove(&key) {
            old.abort();
        }
        streams.insert(key, handle);
    }

    pub async fn stop_stream(&self, key: &str) -> bool {
        let mut streams = self.streams.lock().await;
        if let Some(handle) = streams.remove(key) {
            handle.abort();
            true
        } else {
            false
        }
    }
}
