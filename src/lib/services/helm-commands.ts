import { invoke } from '@tauri-apps/api/core';

export interface HelmRelease {
  name: string;
  namespace: string;
  revision: string;
  status: string;
  chart: string;
  app_version: string;
  updated: string;
}

export interface HelmRepo {
  name: string;
  url: string;
}

export interface HelmChart {
  name: string;
  version: string;
  app_version: string;
  description: string;
}

export async function checkHelm(): Promise<boolean> {
  return await invoke('check_helm_cmd');
}

export async function listHelmReleases(namespace?: string): Promise<HelmRelease[]> {
  return await invoke('list_helm_releases_cmd', { namespace });
}

export async function installHelmChart(
  releaseName: string,
  chart: string,
  namespace: string,
  values?: string,
  setValues?: string[],
): Promise<string> {
  return await invoke('install_helm_chart_cmd', { releaseName, chart, namespace, values, setValues });
}

export async function upgradeHelmRelease(
  releaseName: string,
  chart: string,
  namespace: string,
  values?: string,
): Promise<string> {
  return await invoke('upgrade_helm_release_cmd', { releaseName, chart, namespace, values });
}

export async function uninstallHelmRelease(
  releaseName: string,
  namespace: string,
): Promise<string> {
  return await invoke('uninstall_helm_release_cmd', { releaseName, namespace });
}

export async function rollbackHelmRelease(
  releaseName: string,
  revision: string,
  namespace: string,
): Promise<string> {
  return await invoke('rollback_helm_release_cmd', { releaseName, revision, namespace });
}

export async function getHelmHistory(
  releaseName: string,
  namespace: string,
): Promise<string> {
  return await invoke('get_helm_history_cmd', { releaseName, namespace });
}

export async function listHelmRepos(): Promise<HelmRepo[]> {
  return await invoke('list_helm_repos_cmd');
}

export async function addHelmRepo(name: string, url: string): Promise<string> {
  return await invoke('add_helm_repo_cmd', { name, url });
}

export async function updateHelmRepos(): Promise<string> {
  return await invoke('update_helm_repos_cmd');
}

export async function searchHelmCharts(keyword: string): Promise<HelmChart[]> {
  return await invoke('search_helm_charts_cmd', { keyword });
}

export async function getHelmValues(
  releaseName: string,
  namespace: string,
): Promise<string> {
  return await invoke('get_helm_values_cmd', { releaseName, namespace });
}
