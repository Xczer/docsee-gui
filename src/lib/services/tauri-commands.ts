import { invoke } from '@tauri-apps/api/core';
import type { 
  DockerConnectionStatus, 
  DockerSystemInfo, 
  DockerStats 
} from '../types/docker';
import type { 
  Container, 
  ContainerInspect, 
  ContainerStats,
  ContainerLogLine 
} from '../types/container';
import type { 
  ImageSummary, 
  ImageInspect 
} from '../types/image';

export async function connectDocker(): Promise<boolean> {
  return await invoke('connect_docker');
}

export async function disconnectDocker(): Promise<void> {
  return await invoke('disconnect_docker');
}

export async function getDockerConnectionStatus(): Promise<DockerConnectionStatus> {
  return await invoke('get_docker_connection_status');
}

export async function getSystemInfo(): Promise<DockerSystemInfo> {
  return await invoke('get_system_info');
}

export async function getSystemStats(): Promise<DockerStats> {
  return await invoke('get_system_stats');
}

export async function testDockerConnection(): Promise<boolean> {
  return await invoke('test_docker_connection');
}

export async function getContainers(all: boolean = true): Promise<Container[]> {
  return await invoke('get_containers', { all });
}

export async function getContainerDetails(id: string): Promise<ContainerInspect> {
  return await invoke('get_container_details', { id });
}

export async function startContainer(id: string): Promise<void> {
  return await invoke('start_container_cmd', { id });
}

export async function stopContainer(id: string, timeout?: number): Promise<void> {
  return await invoke('stop_container_cmd', { id, timeout });
}

export async function restartContainer(id: string, timeout?: number): Promise<void> {
  return await invoke('restart_container_cmd', { id, timeout });
}

export async function removeContainer(id: string, force: boolean = false, removeVolumes: boolean = false): Promise<void> {
  return await invoke('remove_container_cmd', { id, force, removeVolumes });
}

export async function killContainer(id: string, signal?: string): Promise<void> {
  return await invoke('kill_container_cmd', { id, signal });
}

export async function getContainerStats(id: string): Promise<ContainerStats> {
  return await invoke('get_container_stats_cmd', { id });
}

export async function getContainerLogs(
  id: string,
  follow?: boolean,
  tail?: string,
  since?: string,
  until?: string
): Promise<ContainerLogLine[]> {
  return await invoke('get_container_logs_cmd', { 
    id, 
    follow, 
    tail, 
    since, 
    until 
  });
}

export async function getImages(all: boolean = false): Promise<ImageSummary[]> {
  return await invoke('get_images', { all });
}

export async function getImageDetails(id: string): Promise<ImageInspect> {
  return await invoke('get_image_details', { id });
}

export async function removeImage(id: string, force: boolean = false, noPrune: boolean = false): Promise<void> {
  return await invoke('remove_image_cmd', { id, force, noPrune });
}

export async function pullImage(name: string, tag?: string): Promise<void> {
  return await invoke('pull_image_cmd', { name, tag });
}

export interface DockerEvent {
  timestamp: number;
  event_type: string;
  action: string;
  actor_id: string;
  actor_name: string;
  actor_attributes: Record<string, string>;
}

export interface PortBinding {
  host_ip?: string;
  host_port: string;
}

export interface CreateContainerConfig {
  name?: string;
  image: string;
  cmd?: string[];
  env?: string[];
  ports?: Record<string, PortBinding[]>;
  volumes?: string[];
  restart_policy?: string;
  memory_limit?: number;
  cpu_shares?: number;
  network_mode?: string;
}

export interface ImageLayer {
  id: string;
  created: number;
  created_by: string;
  size: number;
  comment: string;
  tags: string[];
}

export async function getDockerEvents(sinceSeconds?: number): Promise<DockerEvent[]> {
  return await invoke('get_docker_events_cmd', { sinceSeconds });
}

export async function createContainer(config: CreateContainerConfig): Promise<string> {
  return await invoke('create_container_cmd', { config });
}

export async function getImageHistory(id: string): Promise<ImageLayer[]> {
  return await invoke('get_image_history_cmd', { id });
}

export interface CreateNetworkRequest {
  name: string;
  driver?: string;
  subnet?: string;
  gateway?: string;
  labels?: Record<string, string>;
}

export interface ConnectNetworkRequest {
  container_id: string;
}

export async function createNetwork(options: CreateNetworkRequest): Promise<string> {
  return await invoke('create_network_cmd', { options });
}

export async function connectNetwork(id: string, options: ConnectNetworkRequest): Promise<void> {
  return await invoke('connect_network_cmd', { id, options });
}

export async function disconnectNetwork(id: string, containerId: string): Promise<void> {
  return await invoke('disconnect_network_cmd', { id, containerId });
}

export interface CreateVolumeRequest {
  name: string;
  driver?: string;
  labels?: Record<string, string>;
}

export async function createVolume(options: CreateVolumeRequest): Promise<any> {
  return await invoke('create_volume_cmd', { options });
}

export interface SystemDfResponse {
  images_size: number;
  containers_size: number;
  volumes_size: number;
  build_cache_size: number;
  total_size: number;
  images_count: number;
  containers_count: number;
  volumes_count: number;
  build_cache_count: number;
}

export async function getSystemDf(): Promise<SystemDfResponse> {
  return await invoke('get_system_df_cmd');
}

export async function pauseContainer(id: string): Promise<void> {
  return await invoke('pause_container_cmd', { id });
}

export async function unpauseContainer(id: string): Promise<void> {
  return await invoke('unpause_container_cmd', { id });
}

export async function tagImage(id: string, repo: string, tag: string): Promise<void> {
  return await invoke('tag_image_cmd', { id, repo, tag });
}

export interface ComposeProject {
  name: string;
  status: string;
  config_files: string[];
  services_count: number;
}

export async function listComposeProjects(): Promise<ComposeProject[]> {
  return await invoke('list_compose_projects_cmd');
}

export async function composeUp(projectName: string, envOverrides?: Record<string, string>): Promise<string> {
  return await invoke('compose_up_cmd', { projectName, envOverrides });
}

export async function composeDown(projectName: string, removeVolumes: boolean = false): Promise<string> {
  return await invoke('compose_down_cmd', { projectName, removeVolumes });
}

export async function composeRestart(projectName: string): Promise<string> {
  return await invoke('compose_restart_cmd', { projectName });
}

export async function buildImage(
  contextPath: string,
  dockerfile: string,
  tag: string,
  buildArgs: Record<string, string>,
): Promise<string[]> {
  return await invoke('build_image_cmd', { contextPath, dockerfile, tag, buildArgs });
}

export interface RegistrySearchResult {
  name: string;
  description: string;
  star_count: number;
  is_official: boolean;
}

export interface RegistryTag {
  name: string;
  full_size: number | null;
  last_updated: string | null;
  digest: string | null;
}

export async function searchRegistry(query: string, limit?: number): Promise<RegistrySearchResult[]> {
  return await invoke('search_registry_cmd', { query, limit });
}

export async function getRegistryTags(image: string, page?: number, pageSize?: number): Promise<RegistryTag[]> {
  return await invoke('get_registry_tags_cmd', { image, page, pageSize });
}

export interface DockerContext {
  name: string;
  description: string;
  docker_endpoint: string;
  current: boolean;
}

export async function listContexts(): Promise<DockerContext[]> {
  return await invoke('list_contexts_cmd');
}

export async function switchContext(name: string): Promise<string> {
  return await invoke('switch_context_cmd', { name });
}

export async function connectDockerWithHost(host: string): Promise<boolean> {
  return await invoke('connect_docker_with_host', { host });
}

export async function readComposeFile(path: string): Promise<string> {
  return await invoke('read_compose_file_cmd', { path });
}

export async function writeComposeFile(path: string, content: string): Promise<string> {
  return await invoke('write_compose_file_cmd', { path, content });
}

export async function validateComposeFile(path: string): Promise<string> {
  return await invoke('validate_compose_file_cmd', { path });
}

export async function exportVolume(volumeName: string, outputPath: string): Promise<string> {
  return await invoke('export_volume_cmd', { volumeName, outputPath });
}

export async function importVolume(volumeName: string, inputPath: string): Promise<string> {
  return await invoke('import_volume_cmd', { volumeName, inputPath });
}

export async function renameContainer(id: string, newName: string): Promise<void> {
  return await invoke('rename_container_cmd', { id, newName });
}

export async function commitContainer(id: string, repo: string, tag: string, comment: string, author: string): Promise<string> {
  return await invoke('commit_container_cmd', { id, repo, tag, comment, author });
}

export async function updateContainerResources(
  id: string,
  memoryLimit?: number,
  cpuShares?: number,
  cpusetCpus?: string,
  restartPolicy?: string,
  restartMaxRetries?: number
): Promise<void> {
  return await invoke('update_container_resources_cmd', { id, memoryLimit, cpuShares, cpusetCpus, restartPolicy, restartMaxRetries });
}

export async function exportContainer(id: string, outputPath: string): Promise<void> {
  return await invoke('export_container_cmd', { id, outputPath });
}

export async function importContainer(inputPath: string, repoTag: string): Promise<string> {
  return await invoke('import_container_cmd', { inputPath, repoTag });
}

export async function startLogStream(id: string, tail: number): Promise<void> {
  return await invoke('start_log_stream_cmd', { id, tail });
}

export async function stopLogStream(id: string): Promise<void> {
  return await invoke('stop_log_stream_cmd', { id });
}

export async function startStatsStream(id: string): Promise<void> {
  return await invoke('start_stats_stream_cmd', { id });
}

export async function stopStatsStream(id: string): Promise<void> {
  return await invoke('stop_stats_stream_cmd', { id });
}

export interface DockerRegistryAuth {
  username: string;
  password: string;
  serveraddress: string;
}

export async function pushImage(image: string, tag: string, auth?: DockerRegistryAuth): Promise<string[]> {
  return await invoke('push_image_cmd', { image, tag, auth: auth ?? null });
}

export async function saveImage(imageRefs: string[], outputPath: string): Promise<void> {
  return await invoke('save_image_cmd', { imageRefs, outputPath });
}

export async function loadImage(inputPath: string): Promise<string[]> {
  return await invoke('load_image_cmd', { inputPath });
}

export interface ImagePruneResult {
  items_deleted: string[];
  space_reclaimed: number;
}

export async function pruneImages(danglingOnly: boolean): Promise<ImagePruneResult> {
  return await invoke('prune_images_cmd', { danglingOnly });
}

export interface SystemPruneResult {
  output: string;
}

export async function systemPrune(all: boolean): Promise<SystemPruneResult> {
  return await invoke('system_prune_cmd', { all });
}

export interface ImageScanResult {
  raw_output: string;
  critical: number;
  high: number;
  medium: number;
  low: number;
  available: boolean;
}

export async function scanImage(imageRef: string): Promise<ImageScanResult> {
  return await invoke('scan_image_cmd', { imageRef });
}

export interface VolumeFileEntry {
  name: string;
  is_dir: boolean;
  size: string;
  modified: string;
  permissions: string;
}

export async function browseVolume(volumeName: string, path: string): Promise<VolumeFileEntry[]> {
  return await invoke('browse_volume_cmd', { volumeName, path });
}

export async function readVolumeFile(volumeName: string, filePath: string): Promise<string> {
  return await invoke('read_volume_file_cmd', { volumeName, filePath });
}

export interface ComposeConversionResult {
  yaml: string;
  warnings: string[];
}

export async function containerToCompose(containerId: string): Promise<ComposeConversionResult> {
  return await invoke('container_to_compose_cmd', { containerId });
}

export interface ImageUpdateStatus {
  update_available: boolean;
  current_digest: string;
  latest_digest: string;
  image_ref: string;
}

export interface AutoUpdateResult {
  success: boolean;
  old_image_id: string;
  new_image_id: string;
  new_container_id: string;
  message: string;
}

export async function checkImageUpdate(imageRef: string): Promise<ImageUpdateStatus> {
  return await invoke('check_image_update_cmd', { imageRef });
}

export async function autoUpdateContainer(containerId: string): Promise<AutoUpdateResult> {
  return await invoke('auto_update_container_cmd', { containerId });
}

export async function startPtySession(containerId: string, shell: string): Promise<string> {
  return await invoke('start_pty_session_cmd', { containerId, shell });
}

export async function writePtyInput(sessionId: string, data: number[]): Promise<void> {
  return await invoke('write_pty_input_cmd', { sessionId, data });
}

export async function resizePty(sessionId: string, cols: number, rows: number): Promise<void> {
  return await invoke('resize_pty_cmd', { sessionId, cols, rows });
}

export async function stopPtySession(sessionId: string): Promise<void> {
  return await invoke('stop_pty_session_cmd', { sessionId });
}

export async function attachContainerPty(containerId: string): Promise<string> {
  return await invoke('attach_container_cmd', { containerId });
}

export async function detachContainerPty(sessionId: string): Promise<void> {
  return await invoke('detach_container_cmd', { sessionId });
}

export async function getSwarmInfo(): Promise<any> {
  return await invoke('get_swarm_info_cmd');
}

export async function listSwarmNodes(): Promise<any[]> {
  return await invoke('list_swarm_nodes_cmd');
}

export async function listSwarmServices(): Promise<any[]> {
  return await invoke('list_swarm_services_cmd');
}

export async function getServiceLogs(id: string, tail?: number): Promise<string[]> {
  return await invoke('get_service_logs_cmd', { id, tail });
}

export async function scaleService(id: string, replicas: number): Promise<void> {
  return await invoke('scale_service_cmd', { id, replicas });
}

export async function deployStack(composePath: string, stackName: string): Promise<string> {
  return await invoke('deploy_stack_cmd', { composePath, stackName });
}

export async function removeStack(stackName: string): Promise<string> {
  return await invoke('remove_stack_cmd', { stackName });
}

export async function listStacks(): Promise<any[]> {
  return await invoke('list_stacks_cmd');
}

export async function startComposeWatch(projectName: string, filePath: string, autoRestart: boolean): Promise<void> {
  return await invoke('start_compose_watch_cmd', { projectName, filePath, autoRestart });
}

export async function stopComposeWatch(projectName: string): Promise<void> {
  return await invoke('stop_compose_watch_cmd', { projectName });
}

export async function buildImageStream(
  contextPath: string,
  dockerfile: string,
  tag: string,
  buildArgs: Record<string, string>,
): Promise<void> {
  return await invoke('build_image_stream_cmd', { contextPath, dockerfile, tag, buildArgs });
}

export async function stopBuildStream(tag: string): Promise<void> {
  return await invoke('stop_build_stream_cmd', { tag });
}

export interface ContainerFsChange {
  kind: 'Added' | 'Modified' | 'Deleted';
  path: string;
}

export async function getContainerDiff(id: string): Promise<ContainerFsChange[]> {
  return await invoke('get_container_diff_cmd', { id });
}

export async function updateRestartPolicy(id: string, policy: string, maxRetries?: number): Promise<void> {
  return await invoke('update_restart_policy_cmd', { id, policy, maxRetries });
}

export interface BuildxBuildResult {
  lines: string[];
  platforms: string[];
}

export async function buildxBuild(
  contextPath: string,
  dockerfile: string,
  tag: string,
  platforms: string[],
  buildArgs: Record<string, string>,
  push: boolean,
): Promise<BuildxBuildResult> {
  return await invoke('buildx_build_cmd', { contextPath, dockerfile, tag, platforms, buildArgs, push });
}

export interface AppUpdateInfo {
  update_available: boolean;
  current_version: string;
  latest_version: string;
  release_url: string;
  release_notes: string;
  published_at: string;
}

export async function checkAppUpdate(): Promise<AppUpdateInfo> {
  return await invoke('check_app_update_cmd');
}

// same compose_up_cmd, just passes profiles through
export async function composeUpWithProfiles(
  projectName: string,
  envOverrides?: Record<string, string>,
  profiles?: string[],
): Promise<string> {
  return await invoke('compose_up_cmd', { projectName, envOverrides, profiles });
}

export interface SbomPackage {
  name: string;
  version: string;
  purl: string;
  license: string;
  ecosystem: string;
}

export interface SbomResult {
  image_ref: string;
  packages: SbomPackage[];
  total_packages: number;
  available: boolean;
  raw_output: string;
  generated_at: string;
  format: string;
}

export async function sbomImage(imageRef: string): Promise<SbomResult> {
  return await invoke('sbom_image_cmd', { imageRef });
}

export interface RecordingEntry {
  timestamp: number;
  data: string;
}

export interface RecordingInfo {
  id: string;
  container_id: string;
  container_name: string;
  created_at: string;
  duration_secs: number;
  event_count: number;
  file_path: string;
}

export async function startRecording(sessionId: string): Promise<void> {
  return await invoke('start_recording_cmd', { sessionId });
}

export async function stopRecording(sessionId: string, containerName: string): Promise<RecordingInfo> {
  return await invoke('stop_recording_cmd', { sessionId, containerName });
}

export async function listRecordings(): Promise<RecordingInfo[]> {
  return await invoke('list_recordings_cmd');
}

export async function getRecording(id: string): Promise<RecordingEntry[]> {
  return await invoke('get_recording_cmd', { id });
}

export async function deleteRecording(id: string): Promise<void> {
  return await invoke('delete_recording_cmd', { id });
}

// rust errors come back as string sometimes, object sometimes
export function handleTauriError(error: any): string {
  if (typeof error === 'string') {
    return error;
  }
  if (error?.message) {
    return error.message;
  }
  return 'An unknown error occurred';
}
