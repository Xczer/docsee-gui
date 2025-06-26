use crate::docker::client::DOCKER_CLIENT;
use crate::utils::{log_docker_operation, DockerError, Result};
use bollard::system::EventsOptions;
use chrono::Utc;
use futures_util::stream::TryStreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerEvent {
    pub timestamp: i64,
    pub event_type: String,
    pub action: String,
    pub actor_id: String,
    pub actor_name: String,
    pub actor_attributes: HashMap<String, String>,
}

pub async fn get_docker_events(since_seconds: Option<i64>) -> Result<Vec<DockerEvent>> {
    let client = DOCKER_CLIENT.get_client().await?;

    let since = since_seconds.unwrap_or(300); // default last 5 min
    let now = Utc::now().timestamp();
    let since_time = now - since;

    let mut filters = HashMap::new();
    filters.insert(
        "type".to_string(),
        vec![
            "container".to_string(),
            "image".to_string(),
            "volume".to_string(),
            "network".to_string(),
        ],
    );

    let options = EventsOptions {
        since: Some(since_time.to_string()),
        until: Some(now.to_string()),
        filters,
    };

    match client.events(Some(options)).try_collect::<Vec<_>>().await {
        Ok(events) => {
            let result: Vec<DockerEvent> = events
                .into_iter()
                .map(|e| {
                    let actor = e.actor.unwrap_or_default();
                    DockerEvent {
                        timestamp: e.time.unwrap_or(0),
                        event_type: e.typ.map(|t| t.to_string()).unwrap_or_default(),
                        action: e.action.unwrap_or_default(),
                        actor_id: actor.id.unwrap_or_default(),
                        actor_name: actor
                            .attributes
                            .as_ref()
                            .and_then(|a| a.get("name").cloned())
                            .unwrap_or_default(),
                        actor_attributes: actor.attributes.unwrap_or_default(),
                    }
                })
                .collect();

            log_docker_operation(
                "get_docker_events",
                true,
                Some(&format!("Retrieved {} events", result.len())),
            );
            Ok(result)
        }
        Err(e) => {
            log_docker_operation("get_docker_events", false, Some(&e.to_string()));
            Err(DockerError::Connection(e))
        }
    }
}
