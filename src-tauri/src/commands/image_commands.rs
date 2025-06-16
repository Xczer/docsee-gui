use crate::docker::images::{
    build_image_stream, buildx_build, sbom_image, stop_build_stream, BuildxBuildResult, SbomResult,
};
use crate::docker::{
    build_image, get_image_history, inspect_image, list_images, load_image, prune_images,
    pull_image, push_image, remove_image, save_image, scan_image, tag_image, DockerRegistryAuth,
    ImageDetails, ImageLayer, ImageListItem, ImagePruneResult, ImageScanResult,
};
use crate::utils::Result;
use std::collections::HashMap;

#[tauri::command]
pub async fn get_images(all: bool) -> Result<Vec<ImageListItem>> {
    list_images(all).await
}

#[tauri::command]
pub async fn get_image_details(id: String) -> Result<ImageDetails> {
    inspect_image(&id).await
}

#[tauri::command]
pub async fn remove_image_cmd(id: String, force: bool, no_prune: bool) -> Result<()> {
    remove_image(&id, force, no_prune).await
}

#[tauri::command]
pub async fn pull_image_cmd(name: String, tag: Option<String>) -> Result<()> {
    pull_image(&name, tag.as_deref()).await
}

#[tauri::command]
pub async fn get_image_history_cmd(id: String) -> Result<Vec<ImageLayer>> {
    get_image_history(&id).await
}

#[tauri::command]
pub async fn tag_image_cmd(id: String, repo: String, tag: String) -> Result<()> {
    tag_image(&id, &repo, &tag).await
}

#[tauri::command]
pub async fn build_image_cmd(
    context_path: String,
    dockerfile: String,
    tag: String,
    build_args: HashMap<String, String>,
) -> Result<Vec<String>> {
    build_image(&context_path, &dockerfile, &tag, build_args).await
}

#[tauri::command]
pub async fn prune_images_cmd(dangling_only: bool) -> Result<ImagePruneResult> {
    prune_images(dangling_only).await
}

#[tauri::command]
pub async fn scan_image_cmd(image_ref: String) -> Result<ImageScanResult> {
    scan_image(&image_ref).await
}

#[tauri::command]
pub async fn push_image_cmd(
    image: String,
    tag: String,
    auth: Option<DockerRegistryAuth>,
) -> Result<Vec<String>> {
    push_image(&image, &tag, auth).await
}

#[tauri::command]
pub async fn save_image_cmd(image_refs: Vec<String>, output_path: String) -> Result<()> {
    save_image(image_refs, &output_path).await
}

#[tauri::command]
pub async fn load_image_cmd(input_path: String) -> Result<Vec<String>> {
    load_image(&input_path).await
}

#[tauri::command]
pub async fn build_image_stream_cmd(
    app: tauri::AppHandle,
    context_path: String,
    dockerfile: String,
    tag: String,
    build_args: HashMap<String, String>,
) -> Result<()> {
    build_image_stream(app, &context_path, &dockerfile, &tag, build_args).await
}

#[tauri::command]
pub async fn stop_build_stream_cmd(tag: String) -> Result<()> {
    stop_build_stream(&tag).await
}

#[tauri::command]
pub async fn buildx_build_cmd(
    context_path: String,
    dockerfile: String,
    tag: String,
    platforms: Vec<String>,
    build_args: HashMap<String, String>,
    push: bool,
) -> Result<BuildxBuildResult> {
    buildx_build(
        &context_path,
        &dockerfile,
        &tag,
        platforms,
        build_args,
        push,
    )
    .await
}

#[tauri::command]
pub async fn sbom_image_cmd(image_ref: String) -> Result<SbomResult> {
    sbom_image(&image_ref).await
}
