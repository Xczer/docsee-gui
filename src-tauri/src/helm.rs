use crate::utils::{DockerError, Result};
use serde::{Deserialize, Serialize};
use tokio::process::Command as TokioCommand;

// --- Data Structures ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelmRelease {
    pub name: String,
    pub namespace: String,
    pub revision: String,
    pub status: String,
    pub chart: String,
    pub app_version: String,
    pub updated: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelmRepo {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelmChart {
    pub name: String,
    pub version: String,
    pub app_version: String,
    pub description: String,
}

// --- Helper ---

fn helm_error(msg: impl Into<String>) -> DockerError {
    DockerError::OperationFailed {
        message: msg.into(),
    }
}

async fn run_helm(args: &[&str]) -> Result<String> {
    let output = TokioCommand::new("helm")
        .args(args)
        .output()
        .await
        .map_err(|e| helm_error(format!("Failed to execute helm: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(helm_error(format!("helm error: {}", stderr.trim())));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

// --- Public API ---

pub async fn check_helm_available() -> Result<bool> {
    let result = TokioCommand::new("helm")
        .args(["version", "--short"])
        .output()
        .await;

    match result {
        Ok(output) => Ok(output.status.success()),
        Err(_) => Ok(false),
    }
}

pub async fn list_helm_releases(namespace: Option<&str>) -> Result<Vec<HelmRelease>> {
    let mut args = vec!["ls", "-o", "json"];
    if let Some(ns) = namespace {
        args.push("-n");
        args.push(ns);
    } else {
        args.push("--all-namespaces");
    }

    let output = run_helm(&args).await?;

    if output.trim().is_empty() || output.trim() == "[]" {
        return Ok(Vec::new());
    }

    let parsed: Vec<serde_json::Value> = serde_json::from_str(&output)
        .map_err(|e| helm_error(format!("Failed to parse helm releases: {}", e)))?;

    let mut releases = Vec::new();
    for item in &parsed {
        releases.push(HelmRelease {
            name: item["name"].as_str().unwrap_or("").to_string(),
            namespace: item["namespace"].as_str().unwrap_or("").to_string(),
            revision: item["revision"].as_str().unwrap_or("").to_string(),
            status: item["status"].as_str().unwrap_or("").to_string(),
            chart: item["chart"].as_str().unwrap_or("").to_string(),
            app_version: item["app_version"].as_str().unwrap_or("").to_string(),
            updated: item["updated"].as_str().unwrap_or("").to_string(),
        });
    }

    Ok(releases)
}

pub async fn install_helm_chart(
    release_name: &str,
    chart: &str,
    namespace: &str,
    values: Option<&str>,
    set_values: Option<Vec<String>>,
) -> Result<String> {
    let mut args = vec![
        "install",
        release_name,
        chart,
        "-n",
        namespace,
        "--create-namespace",
    ];

    let values_file;
    if let Some(v) = values {
        args.push("-f");
        values_file = v.to_string();
        args.push(&values_file);
    }

    let set_strs: Vec<String>;
    if let Some(sets) = set_values {
        set_strs = sets;
        for s in &set_strs {
            args.push("--set");
            args.push(s);
        }
    }

    let output = run_helm(&args).await?;
    Ok(output.trim().to_string())
}

pub async fn upgrade_helm_release(
    release_name: &str,
    chart: &str,
    namespace: &str,
    values: Option<&str>,
) -> Result<String> {
    let mut args = vec!["upgrade", release_name, chart, "-n", namespace];

    let values_file;
    if let Some(v) = values {
        args.push("-f");
        values_file = v.to_string();
        args.push(&values_file);
    }

    let output = run_helm(&args).await?;
    Ok(output.trim().to_string())
}

pub async fn uninstall_helm_release(release_name: &str, namespace: &str) -> Result<String> {
    let output = run_helm(&["uninstall", release_name, "-n", namespace]).await?;
    Ok(output.trim().to_string())
}

pub async fn rollback_helm_release(
    release_name: &str,
    revision: &str,
    namespace: &str,
) -> Result<String> {
    let output = run_helm(&["rollback", release_name, revision, "-n", namespace]).await?;
    Ok(output.trim().to_string())
}

pub async fn get_helm_release_history(release_name: &str, namespace: &str) -> Result<String> {
    let output = run_helm(&["history", release_name, "-n", namespace, "-o", "json"]).await?;
    Ok(output)
}

pub async fn list_helm_repos() -> Result<Vec<HelmRepo>> {
    let output = run_helm(&["repo", "list", "-o", "json"]).await;

    // helm repo list returns error when no repos exist
    let output = match output {
        Ok(o) => o,
        Err(_) => return Ok(Vec::new()),
    };

    if output.trim().is_empty() || output.trim() == "[]" {
        return Ok(Vec::new());
    }

    let parsed: Vec<serde_json::Value> = serde_json::from_str(&output)
        .map_err(|e| helm_error(format!("Failed to parse helm repos: {}", e)))?;

    let mut repos = Vec::new();
    for item in &parsed {
        repos.push(HelmRepo {
            name: item["name"].as_str().unwrap_or("").to_string(),
            url: item["url"].as_str().unwrap_or("").to_string(),
        });
    }

    Ok(repos)
}

pub async fn add_helm_repo(name: &str, url: &str) -> Result<String> {
    let output = run_helm(&["repo", "add", name, url]).await?;
    Ok(output.trim().to_string())
}

pub async fn update_helm_repos() -> Result<String> {
    let output = run_helm(&["repo", "update"]).await?;
    Ok(output.trim().to_string())
}

pub async fn search_helm_charts(keyword: &str) -> Result<Vec<HelmChart>> {
    let output = run_helm(&["search", "repo", keyword, "-o", "json"]).await?;

    if output.trim().is_empty() || output.trim() == "[]" {
        return Ok(Vec::new());
    }

    let parsed: Vec<serde_json::Value> = serde_json::from_str(&output)
        .map_err(|e| helm_error(format!("Failed to parse helm charts: {}", e)))?;

    let mut charts = Vec::new();
    for item in &parsed {
        charts.push(HelmChart {
            name: item["name"].as_str().unwrap_or("").to_string(),
            version: item["version"].as_str().unwrap_or("").to_string(),
            app_version: item["app_version"].as_str().unwrap_or("").to_string(),
            description: item["description"].as_str().unwrap_or("").to_string(),
        });
    }

    Ok(charts)
}

pub async fn get_helm_values(release_name: &str, namespace: &str) -> Result<String> {
    let output = run_helm(&["get", "values", release_name, "-n", namespace, "--all"]).await?;
    Ok(output)
}
