use crate::utils::{DockerError, Result};
use serde::{Deserialize, Serialize};
use tokio::process::Command as TokioCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrySearchResult {
    pub name: String,
    pub description: String,
    pub star_count: i64,
    pub is_official: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryTag {
    pub name: String,
    pub full_size: Option<i64>,
    pub last_updated: Option<String>,
    pub digest: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DockerSearchLine {
    #[serde(alias = "Name")]
    name: Option<String>,
    #[serde(alias = "Description")]
    description: Option<String>,
    #[serde(alias = "StarCount")]
    star_count: Option<serde_json::Value>,
    #[serde(alias = "IsOfficial")]
    is_official: Option<serde_json::Value>,
}

pub async fn search_registry(query: &str, limit: u32) -> Result<Vec<RegistrySearchResult>> {
    let limit_str = limit.to_string();
    let output = TokioCommand::new("docker")
        .args([
            "search",
            "--format",
            "{{json .}}",
            "--limit",
            &limit_str,
            query,
        ])
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to search registry: {e}"),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(DockerError::OperationFailed {
            message: format!("Registry search failed: {stderr}"),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut results = Vec::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(entry) = serde_json::from_str::<DockerSearchLine>(trimmed) {
            let star_count = match &entry.star_count {
                Some(serde_json::Value::Number(n)) => n.as_i64().unwrap_or(0),
                Some(serde_json::Value::String(s)) => s.parse::<i64>().unwrap_or(0),
                _ => 0,
            };
            let is_official = match &entry.is_official {
                Some(serde_json::Value::Bool(b)) => *b,
                Some(serde_json::Value::String(s)) => s == "[OK]" || s.to_lowercase() == "true",
                _ => false,
            };
            results.push(RegistrySearchResult {
                name: entry.name.unwrap_or_default(),
                description: entry.description.unwrap_or_default(),
                star_count,
                is_official,
            });
        }
    }

    Ok(results)
}

#[derive(Debug, Deserialize)]
struct HubTagsResponse {
    results: Option<Vec<HubTag>>,
}

#[derive(Debug, Deserialize)]
struct HubTag {
    name: Option<String>,
    full_size: Option<i64>,
    last_updated: Option<String>,
    digest: Option<String>,
}

pub async fn get_registry_tags(image: &str, page: u32, page_size: u32) -> Result<Vec<RegistryTag>> {
    let (namespace, repo) = if image.contains('/') {
        let parts: Vec<&str> = image.splitn(2, '/').collect();
        (parts[0].to_string(), parts[1].to_string())
    } else {
        ("library".to_string(), image.to_string())
    };

    let url = format!(
        "https://hub.docker.com/v2/repositories/{namespace}/{repo}/tags/?page={page}&page_size={page_size}"
    );

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to fetch tags: {e}"),
        })?;

    if !response.status().is_success() {
        return Err(DockerError::OperationFailed {
            message: format!("Failed to fetch tags: HTTP {}", response.status()),
        });
    }

    let hub_response: HubTagsResponse =
        response
            .json()
            .await
            .map_err(|e| DockerError::OperationFailed {
                message: format!("Failed to parse tags response: {e}"),
            })?;

    let tags = hub_response
        .results
        .unwrap_or_default()
        .into_iter()
        .map(|t| RegistryTag {
            name: t.name.unwrap_or_default(),
            full_size: t.full_size,
            last_updated: t.last_updated,
            digest: t.digest,
        })
        .collect();

    Ok(tags)
}
