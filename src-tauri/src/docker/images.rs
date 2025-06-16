use crate::docker::client::DOCKER_CLIENT;
use crate::docker::streaming::STREAM_MANAGER;
use crate::utils::{log_docker_operation, DockerError, Result};
use bollard::image::{
    CreateImageOptions, ListImagesOptions, PruneImagesOptions, RemoveImageOptions,
};
use bollard::models::{ImageInspect as BollardImageInspect, ImageSummary as BollardImageSummary};
use futures_util::stream::TryStreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::Emitter;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command as TokioCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageListItem {
    pub id: String,
    pub parent_id: String,
    pub repo_tags: Vec<String>,
    pub repo_digests: Vec<String>,
    pub created: i64,
    pub size: i64,
    pub virtual_size: i64,
    pub shared_size: i64,
    pub labels: HashMap<String, String>,
    pub containers: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageDetails {
    pub id: String,
    pub repo_tags: Vec<String>,
    pub repo_digests: Vec<String>,
    pub parent: String,
    pub comment: String,
    pub created: String,
    pub container: String,
    pub container_config: serde_json::Value,
    pub docker_version: String,
    pub author: String,
    pub config: serde_json::Value,
    pub architecture: String,
    pub os: String,
    pub size: i64,
    pub virtual_size: i64,
    pub graph_driver: GraphDriver,
    pub root_fs: RootFs,
    pub metadata: ImageMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphDriver {
    pub name: String,
    pub data: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootFs {
    pub r#type: String,
    pub layers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageMetadata {
    pub last_tag_time: String,
}

pub async fn list_images(all: bool) -> Result<Vec<ImageListItem>> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(ListImagesOptions::<String> {
        all,
        ..Default::default()
    });

    match client.list_images(options).await {
        Ok(images) => {
            let result: Vec<ImageListItem> =
                images.into_iter().map(convert_image_summary).collect();

            log_docker_operation(
                "list_images",
                true,
                Some(&format!("Found {} images", result.len())),
            );
            Ok(result)
        }
        Err(e) => {
            log_docker_operation("list_images", false, Some(&e.to_string()));
            Err(DockerError::Connection(e))
        }
    }
}

pub async fn inspect_image(id: &str) -> Result<ImageDetails> {
    let client = DOCKER_CLIENT.get_client().await?;

    match client.inspect_image(id).await {
        Ok(image) => {
            let result = convert_image_inspect(image);
            log_docker_operation(
                "inspect_image",
                true,
                Some(&format!("Inspected image {id}")),
            );
            Ok(result)
        }
        Err(e) => {
            log_docker_operation("inspect_image", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ImageNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn remove_image(id: &str, force: bool, no_prune: bool) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(RemoveImageOptions {
        force,
        noprune: no_prune,
    });

    match client.remove_image(id, options, None).await {
        Ok(_) => {
            log_docker_operation("remove_image", true, Some(&format!("Removed image {id}")));
            Ok(())
        }
        Err(e) => {
            log_docker_operation("remove_image", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ImageNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn pull_image(name: &str, tag: Option<&str>) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    let image_name = if let Some(tag) = tag {
        format!("{name}:{tag}")
    } else {
        name.to_string()
    };

    let options = Some(CreateImageOptions {
        from_image: image_name.clone(),
        ..Default::default()
    });

    match client
        .create_image(options, None, None)
        .try_collect::<Vec<_>>()
        .await
    {
        Ok(_) => {
            log_docker_operation(
                "pull_image",
                true,
                Some(&format!("Pulled image {image_name}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("pull_image", false, Some(&e.to_string()));
            Err(DockerError::Connection(e))
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageLayer {
    pub id: String,
    pub created: i64,
    pub created_by: String,
    pub size: i64,
    pub comment: String,
    pub tags: Vec<String>,
}

pub async fn get_image_history(id: &str) -> Result<Vec<ImageLayer>> {
    let client = DOCKER_CLIENT.get_client().await?;

    match client.image_history(id).await {
        Ok(history) => {
            let result: Vec<ImageLayer> = history
                .into_iter()
                .map(|h| ImageLayer {
                    id: h.id,
                    created: h.created,
                    created_by: h.created_by,
                    size: h.size,
                    comment: h.comment,
                    tags: h.tags,
                })
                .collect();

            log_docker_operation(
                "get_image_history",
                true,
                Some(&format!(
                    "Retrieved {} layers for image {}",
                    result.len(),
                    id
                )),
            );
            Ok(result)
        }
        Err(e) => {
            log_docker_operation("get_image_history", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ImageNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn tag_image(id: &str, repo: &str, tag: &str) -> Result<()> {
    let client = DOCKER_CLIENT.get_client().await?;

    use bollard::image::TagImageOptions;

    let options = Some(TagImageOptions {
        repo: repo.to_string(),
        tag: tag.to_string(),
    });

    match client.tag_image(id, options).await {
        Ok(_) => {
            log_docker_operation(
                "tag_image",
                true,
                Some(&format!("Tagged image {id} as {repo}:{tag}")),
            );
            Ok(())
        }
        Err(e) => {
            log_docker_operation("tag_image", false, Some(&e.to_string()));
            if e.to_string().contains("404") {
                Err(DockerError::ImageNotFound { id: id.to_string() })
            } else {
                Err(DockerError::Connection(e))
            }
        }
    }
}

pub async fn build_image(
    context_path: &str,
    dockerfile: &str,
    tag: &str,
    build_args: HashMap<String, String>,
) -> Result<Vec<String>> {
    let mut args = vec![
        "build".to_string(),
        "-t".to_string(),
        tag.to_string(),
        "-f".to_string(),
        dockerfile.to_string(),
    ];

    for (key, value) in &build_args {
        args.push("--build-arg".to_string());
        args.push(format!("{key}={value}"));
    }

    args.push(context_path.to_string());

    let output = TokioCommand::new("docker")
        .args(&args)
        .output()
        .await
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to run docker build: {e}"),
        })?;

    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    if !output.status.success() {
        log_docker_operation("build_image", false, Some(&combined));
        return Err(DockerError::OperationFailed {
            message: format!("docker build failed: {combined}"),
        });
    }

    let lines: Vec<String> = combined.lines().map(|l| l.to_string()).collect();

    log_docker_operation("build_image", true, Some(&format!("Built image {tag}")));

    Ok(lines)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImagePruneResult {
    pub items_deleted: Vec<String>,
    pub space_reclaimed: u64,
}

pub async fn prune_images(dangling_only: bool) -> Result<ImagePruneResult> {
    let client = DOCKER_CLIENT.get_client().await?;

    let mut filters = HashMap::new();
    if dangling_only {
        filters.insert("dangling", vec!["true"]);
    }

    let options = Some(PruneImagesOptions { filters });

    match client.prune_images(options).await {
        Ok(response) => {
            let items_deleted: Vec<String> = response
                .images_deleted
                .unwrap_or_default()
                .into_iter()
                .filter_map(|item| item.untagged.or(item.deleted))
                .collect();
            let space_reclaimed = response.space_reclaimed.unwrap_or(0) as u64;

            log_docker_operation(
                "prune_images",
                true,
                Some(&format!(
                    "Pruned {} images, reclaimed {} bytes",
                    items_deleted.len(),
                    space_reclaimed
                )),
            );
            Ok(ImagePruneResult {
                items_deleted,
                space_reclaimed,
            })
        }
        Err(e) => {
            log_docker_operation("prune_images", false, Some(&e.to_string()));
            Err(DockerError::Connection(e))
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageScanResult {
    pub raw_output: String,
    pub critical: u32,
    pub high: u32,
    pub medium: u32,
    pub low: u32,
    pub available: bool,
}

pub async fn scan_image(image_ref: &str) -> Result<ImageScanResult> {
    let output = TokioCommand::new("docker")
        .args(["scout", "quickview", image_ref])
        .output()
        .await;

    match output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            let combined = format!("{stdout}{stderr}");

            if !output.status.success() {
                if combined.contains("unknown command") || combined.contains("not found") {
                    log_docker_operation("scan_image", false, Some("Docker Scout not available"));
                    return Ok(ImageScanResult {
                        raw_output: "Docker Scout is not available. Install it with: curl -fsSL https://raw.githubusercontent.com/docker/scout-cli/main/install.sh | sh".to_string(),
                        critical: 0,
                        high: 0,
                        medium: 0,
                        low: 0,
                        available: false,
                    });
                }
                log_docker_operation("scan_image", false, Some(&combined));
                return Err(DockerError::OperationFailed { message: combined });
            }

            let critical = parse_severity_count(&combined, "critical");
            let high = parse_severity_count(&combined, "high");
            let medium = parse_severity_count(&combined, "medium");
            let low = parse_severity_count(&combined, "low");

            log_docker_operation(
                "scan_image",
                true,
                Some(&format!(
                    "Scanned {image_ref}: C{critical}/H{high}/M{medium}/L{low}"
                )),
            );

            Ok(ImageScanResult {
                raw_output: combined,
                critical,
                high,
                medium,
                low,
                available: true,
            })
        }
        Err(e) => {
            log_docker_operation("scan_image", false, Some(&e.to_string()));
            Ok(ImageScanResult {
                raw_output: format!("Failed to run Docker Scout: {e}"),
                critical: 0,
                high: 0,
                medium: 0,
                low: 0,
                available: false,
            })
        }
    }
}

fn parse_severity_count(text: &str, severity: &str) -> u32 {
    for line in text.lines() {
        let lower = line.to_lowercase();
        if lower.contains(severity) {
            for word in line.split_whitespace() {
                if let Ok(n) = word.parse::<u32>() {
                    return n;
                }
            }
        }
    }
    0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerRegistryAuth {
    pub username: String,
    pub password: String,
    pub serveraddress: String,
}

pub async fn push_image(
    image: &str,
    tag: &str,
    auth: Option<DockerRegistryAuth>,
) -> Result<Vec<String>> {
    use bollard::auth::DockerCredentials;
    use bollard::image::PushImageOptions;
    use futures_util::StreamExt;

    let client = DOCKER_CLIENT.get_client().await?;

    let options = Some(PushImageOptions { tag });

    let credentials = auth.map(|a| DockerCredentials {
        username: Some(a.username),
        password: Some(a.password),
        serveraddress: Some(a.serveraddress),
        ..Default::default()
    });

    let mut stream = client.push_image(image, options, credentials);
    let mut messages: Vec<String> = Vec::new();

    while let Some(result) = stream.next().await {
        match result {
            Ok(output) => {
                if let Some(status) = &output.status {
                    messages.push(status.clone());
                }
                if let Some(error) = &output.error {
                    log_docker_operation("push_image", false, Some(error));
                    return Err(DockerError::OperationFailed {
                        message: error.clone(),
                    });
                }
            }
            Err(e) => {
                log_docker_operation("push_image", false, Some(&e.to_string()));
                return Err(DockerError::Connection(e));
            }
        }
    }

    log_docker_operation(
        "push_image",
        true,
        Some(&format!("Pushed image {image}:{tag}")),
    );
    Ok(messages)
}

pub async fn save_image(image_refs: Vec<String>, output_path: &str) -> Result<()> {
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;

    let client = DOCKER_CLIENT.get_client().await?;

    let mut file = tokio::fs::File::create(output_path)
        .await
        .map_err(|e| DockerError::Io(e))?;

    // bollard export_image ek hi image leta hai, isliye multiple aane pe pehla use kar rahe hain
    let image_name = image_refs
        .first()
        .ok_or_else(|| DockerError::OperationFailed {
            message: "No image references provided".to_string(),
        })?;

    let mut stream = client.export_image(image_name);

    while let Some(result) = stream.next().await {
        match result {
            Ok(bytes) => {
                file.write_all(&bytes)
                    .await
                    .map_err(|e| DockerError::Io(e))?;
            }
            Err(e) => {
                log_docker_operation("save_image", false, Some(&e.to_string()));
                return Err(DockerError::Connection(e));
            }
        }
    }

    file.flush().await.map_err(|e| DockerError::Io(e))?;

    log_docker_operation(
        "save_image",
        true,
        Some(&format!("Saved image to {output_path}")),
    );
    Ok(())
}

pub async fn load_image(input_path: &str) -> Result<Vec<String>> {
    use bollard::image::ImportImageOptions;
    use futures_util::StreamExt;

    let client = DOCKER_CLIENT.get_client().await?;

    let file_bytes = tokio::fs::read(input_path)
        .await
        .map_err(|e| DockerError::Io(e))?;

    let options = ImportImageOptions { quiet: false };

    let mut stream = client.import_image(options, file_bytes.into(), None);
    let mut messages: Vec<String> = Vec::new();

    while let Some(result) = stream.next().await {
        match result {
            Ok(output) => {
                if let Some(error) = &output.error {
                    log_docker_operation("load_image", false, Some(error));
                    return Err(DockerError::OperationFailed {
                        message: error.clone(),
                    });
                }
                if let Some(stream_msg) = &output.stream {
                    let trimmed = stream_msg.trim();
                    if !trimmed.is_empty() {
                        messages.push(trimmed.to_string());
                    }
                }
            }
            Err(e) => {
                log_docker_operation("load_image", false, Some(&e.to_string()));
                return Err(DockerError::Connection(e));
            }
        }
    }

    log_docker_operation(
        "load_image",
        true,
        Some(&format!("Loaded image from {input_path}")),
    );
    Ok(messages)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildOutputEvent {
    pub line: String,
    pub stream: String, // "stdout" or "stderr"
    pub step: Option<String>,
    pub total_steps: Option<u32>,
    pub current_step: Option<u32>,
    pub finished: bool,
    pub success: bool,
    pub tag: String,
}

/// runs `docker build` as a child, reads stdout/stderr line by line, pulls out the
/// "Step X/Y" progress and pushes build-output events to the frontend.
pub async fn build_image_stream(
    app: tauri::AppHandle,
    context_path: &str,
    dockerfile: &str,
    tag: &str,
    build_args: HashMap<String, String>,
) -> Result<()> {
    let mut args = vec![
        "build".to_string(),
        "-t".to_string(),
        tag.to_string(),
        "-f".to_string(),
        dockerfile.to_string(),
    ];

    for (key, value) in &build_args {
        args.push("--build-arg".to_string());
        args.push(format!("{key}={value}"));
    }

    args.push(context_path.to_string());

    let mut child = TokioCommand::new("docker")
        .args(&args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| DockerError::OperationFailed {
            message: format!("Failed to spawn docker build: {e}"),
        })?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let stream_key = format!("build-{}", tag);
    let tag_owned = tag.to_string();

    log_docker_operation(
        "build_image_stream",
        true,
        Some(&format!("Started streaming build for {tag}")),
    );

    let handle = tokio::spawn(async move {
        let mut total_steps: Option<u32> = None;
        let mut current_step: Option<u32> = None;

        // stdout apne task mein, stderr alag, warna dono block kar sakte hain
        let app_stdout = app.clone();
        let tag_stdout = tag_owned.clone();
        let stdout_handle = if let Some(stdout) = stdout {
            let handle = tokio::spawn(async move {
                let reader = BufReader::new(stdout);
                let mut lines = reader.lines();
                let mut steps_info: (Option<u32>, Option<u32>) = (None, None);

                while let Ok(Some(line)) = lines.next_line().await {
                    let mut step_str: Option<String> = None;
                    if let Some(rest) = line.strip_prefix("Step ") {
                        if let Some(slash_pos) = rest.find('/') {
                            if let Ok(current) = rest[..slash_pos].trim().parse::<u32>() {
                                // line usually "Step X/Y :", so cut total at the first non-digit
                                let total_part = &rest[slash_pos + 1..];
                                let total_end = total_part
                                    .find(|c: char| !c.is_ascii_digit())
                                    .unwrap_or(total_part.len());
                                if let Ok(total) = total_part[..total_end].trim().parse::<u32>() {
                                    steps_info = (Some(current), Some(total));
                                    step_str = Some(format!("Step {}/{}", current, total));
                                }
                            }
                        }
                    }

                    let event = BuildOutputEvent {
                        line: line.clone(),
                        stream: "stdout".to_string(),
                        step: step_str,
                        total_steps: steps_info.1,
                        current_step: steps_info.0,
                        finished: false,
                        success: false,
                        tag: tag_stdout.clone(),
                    };
                    let _ = app_stdout.emit("build-output", &event);
                }

                steps_info
            });
            Some(handle)
        } else {
            None
        };

        let app_stderr = app.clone();
        let tag_stderr = tag_owned.clone();
        let stderr_handle = if let Some(stderr) = stderr {
            let handle = tokio::spawn(async move {
                let reader = BufReader::new(stderr);
                let mut lines = reader.lines();

                while let Ok(Some(line)) = lines.next_line().await {
                    let event = BuildOutputEvent {
                        line: line.clone(),
                        stream: "stderr".to_string(),
                        step: None,
                        total_steps: None,
                        current_step: None,
                        finished: false,
                        success: false,
                        tag: tag_stderr.clone(),
                    };
                    let _ = app_stderr.emit("build-output", &event);
                }
            });
            Some(handle)
        } else {
            None
        };

        // wait for both readers before checking the process exit
        if let Some(h) = stdout_handle {
            if let Ok(steps) = h.await {
                total_steps = steps.1;
                current_step = steps.0;
            }
        }
        if let Some(h) = stderr_handle {
            let _ = h.await;
        }

        let success = match child.wait().await {
            Ok(status) => status.success(),
            Err(_) => false,
        };

        let final_event = BuildOutputEvent {
            line: if success {
                format!("Successfully built image: {}", tag_owned)
            } else {
                format!("Build failed for image: {}", tag_owned)
            },
            stream: "stdout".to_string(),
            step: None,
            total_steps,
            current_step,
            finished: true,
            success,
            tag: tag_owned.clone(),
        };
        let _ = app.emit("build-output", &final_event);

        log_docker_operation(
            "build_image_stream",
            success,
            Some(&format!(
                "Build {} for image {}",
                if success { "completed" } else { "failed" },
                tag_owned
            )),
        );
    });

    STREAM_MANAGER.start_stream(stream_key, handle).await;
    Ok(())
}

pub async fn stop_build_stream(tag: &str) -> Result<()> {
    STREAM_MANAGER.stop_stream(&format!("build-{}", tag)).await;

    log_docker_operation(
        "stop_build_stream",
        true,
        Some(&format!("Stopped build stream for {tag}")),
    );

    Ok(())
}

fn convert_image_summary(image: BollardImageSummary) -> ImageListItem {
    ImageListItem {
        id: image.id,
        parent_id: image.parent_id,
        repo_tags: image.repo_tags,
        repo_digests: image.repo_digests,
        created: image.created,
        size: image.size,
        virtual_size: image.virtual_size.unwrap_or_default(),
        shared_size: image.shared_size,
        labels: image.labels,
        containers: image.containers,
    }
}

fn convert_image_inspect(image: BollardImageInspect) -> ImageDetails {
    ImageDetails {
        id: image.id.unwrap_or_default(),
        repo_tags: image.repo_tags.unwrap_or_default(),
        repo_digests: image.repo_digests.unwrap_or_default(),
        parent: image.parent.unwrap_or_default(),
        comment: image.comment.unwrap_or_default(),
        created: image.created.unwrap_or_default(),
        container: image.container.unwrap_or_default(),
        container_config: serde_json::to_value(&image.container_config).unwrap_or_default(),
        docker_version: image.docker_version.unwrap_or_default(),
        author: image.author.unwrap_or_default(),
        config: serde_json::to_value(&image.config).unwrap_or_default(),
        architecture: image.architecture.unwrap_or_default(),
        os: image.os.unwrap_or_default(),
        size: image.size.unwrap_or_default(),
        virtual_size: image.virtual_size.unwrap_or_default(),
        graph_driver: GraphDriver {
            name: image
                .graph_driver
                .as_ref()
                .map(|gd| gd.name.clone())
                .unwrap_or_default(),
            data: image
                .graph_driver
                .as_ref()
                .map(|gd| gd.data.clone())
                .unwrap_or_default(),
        },
        root_fs: RootFs {
            r#type: image
                .root_fs
                .as_ref()
                .map(|rf| rf.typ.clone())
                .unwrap_or_default(),
            layers: image
                .root_fs
                .as_ref()
                .and_then(|rf| rf.layers.clone())
                .unwrap_or_default(),
        },
        metadata: ImageMetadata {
            last_tag_time: image
                .metadata
                .as_ref()
                .and_then(|m| m.last_tag_time.clone())
                .unwrap_or_default(),
        },
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildxBuildResult {
    pub lines: Vec<String>,
    pub platforms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SbomPackage {
    pub name: String,
    pub version: String,
    pub purl: String,
    pub license: String,
    pub ecosystem: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SbomResult {
    pub image_ref: String,
    pub packages: Vec<SbomPackage>,
    pub total_packages: usize,
    pub available: bool,
    pub raw_output: String,
    pub generated_at: String,
    pub format: String,
}

pub async fn sbom_image(image_ref: &str) -> Result<SbomResult> {
    // scout pehle try karo
    let scout_output = TokioCommand::new("docker")
        .args(["scout", "sbom", "--format", "spdx-json", image_ref])
        .output()
        .await;

    let (raw, available) = match scout_output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).to_string();
            if out.status.success() && !stdout.trim().is_empty() && stdout.contains("spdxVersion") {
                (stdout, true)
            } else if stderr.contains("unknown command")
                || stderr.contains("not found")
                || !out.status.success()
            {
                // scout nahi mila to old buildkit sbom plugin try karo
                let fallback = TokioCommand::new("docker")
                    .args(["sbom", "--format", "spdx-json", image_ref])
                    .output()
                    .await;
                match fallback {
                    Ok(fb) if fb.status.success() => {
                        (String::from_utf8_lossy(&fb.stdout).to_string(), true)
                    }
                    _ => {
                        return Ok(SbomResult {
                            image_ref: image_ref.to_string(),
                            packages: vec![],
                            total_packages: 0,
                            available: false,
                            raw_output: "Docker Scout SBOM is not available.\nInstall Docker Scout: https://docs.docker.com/scout/install/".to_string(),
                            generated_at: chrono::Utc::now().to_rfc3339(),
                            format: "none".to_string(),
                        });
                    }
                }
            } else {
                (format!("{stdout}{stderr}"), false)
            }
        }
        Err(e) => {
            return Ok(SbomResult {
                image_ref: image_ref.to_string(),
                packages: vec![],
                total_packages: 0,
                available: false,
                raw_output: format!("Failed to run docker scout: {e}"),
                generated_at: chrono::Utc::now().to_rfc3339(),
                format: "none".to_string(),
            });
        }
    };

    if !available {
        return Ok(SbomResult {
            image_ref: image_ref.to_string(),
            packages: vec![],
            total_packages: 0,
            available: false,
            raw_output: raw,
            generated_at: chrono::Utc::now().to_rfc3339(),
            format: "spdx-json".to_string(),
        });
    }

    let packages = parse_spdx_packages(&raw);
    let total = packages.len();

    log_docker_operation(
        "sbom_image",
        true,
        Some(&format!("SBOM for {image_ref}: {total} packages")),
    );

    Ok(SbomResult {
        image_ref: image_ref.to_string(),
        packages,
        total_packages: total,
        available: true,
        raw_output: raw,
        generated_at: chrono::Utc::now().to_rfc3339(),
        format: "spdx-json".to_string(),
    })
}

fn parse_spdx_packages(spdx_json: &str) -> Vec<SbomPackage> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(spdx_json) else {
        return vec![];
    };

    let Some(pkgs) = val.get("packages").and_then(|v| v.as_array()) else {
        return vec![];
    };

    pkgs.iter()
        .filter_map(|p| {
            let name = p.get("name")?.as_str()?.to_string();
            let version = p
                .get("versionInfo")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            let purl = p
                .get("externalRefs")
                .and_then(|refs| refs.as_array())
                .and_then(|refs| {
                    refs.iter()
                        .find(|r| r.get("referenceType").and_then(|t| t.as_str()) == Some("purl"))
                })
                .and_then(|r| r.get("referenceLocator"))
                .and_then(|l| l.as_str())
                .unwrap_or("")
                .to_string();
            let license = p
                .get("licenseConcluded")
                .or_else(|| p.get("licenseDeclared"))
                .and_then(|l| l.as_str())
                .unwrap_or("NOASSERTION")
                .to_string();
            // purl prefix se ecosystem nikaal lo (pkg:npm/... etc)
            let ecosystem = if purl.starts_with("pkg:npm") {
                "npm"
            } else if purl.starts_with("pkg:pypi") {
                "pypi"
            } else if purl.starts_with("pkg:cargo") {
                "cargo"
            } else if purl.starts_with("pkg:golang") {
                "go"
            } else if purl.starts_with("pkg:deb") {
                "deb"
            } else if purl.starts_with("pkg:apk") {
                "apk"
            } else if purl.starts_with("pkg:rpm") {
                "rpm"
            } else if purl.starts_with("pkg:maven") {
                "maven"
            } else if purl.starts_with("pkg:gem") {
                "gem"
            } else {
                "other"
            }
            .to_string();
            Some(SbomPackage {
                name,
                version,
                purl,
                license,
                ecosystem,
            })
        })
        .collect()
}

pub async fn buildx_build(
    context_path: &str,
    dockerfile: &str,
    tag: &str,
    platforms: Vec<String>,
    build_args: HashMap<String, String>,
    push: bool,
) -> Result<BuildxBuildResult> {
    let mut args = vec!["buildx".to_string(), "build".to_string()];

    if !platforms.is_empty() {
        args.push("--platform".to_string());
        args.push(platforms.join(","));
    }

    args.push("-f".to_string());
    args.push(dockerfile.to_string());
    args.push("-t".to_string());
    args.push(tag.to_string());

    for (k, v) in &build_args {
        args.push("--build-arg".to_string());
        args.push(format!("{k}={v}"));
    }

    if push {
        args.push("--push".to_string());
    } else {
        args.push("--load".to_string());
    }

    args.push(context_path.to_string());

    let output = TokioCommand::new("docker")
        .args(&args)
        .output()
        .await
        .map_err(DockerError::Io)?;

    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    if !output.status.success() {
        return Err(DockerError::OperationFailed {
            message: format!("docker buildx build failed: {combined}"),
        });
    }

    let lines: Vec<String> = combined.lines().map(|l| l.to_string()).collect();
    log_docker_operation(
        "buildx_build",
        true,
        Some(&format!("Built {tag} for platforms: {:?}", platforms)),
    );

    Ok(BuildxBuildResult { lines, platforms })
}
