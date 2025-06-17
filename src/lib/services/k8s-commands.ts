import { invoke } from '@tauri-apps/api/core';
import type {
  K8sContext,
  K8sNamespace,
  K8sPod,
  K8sDeployment,
  K8sService,
} from '../types/kubernetes';

export async function checkKubectl(): Promise<boolean> {
  return await invoke('check_kubectl_cmd');
}

export async function getK8sContexts(): Promise<K8sContext[]> {
  return await invoke('get_k8s_contexts_cmd');
}

export async function switchK8sContext(name: string): Promise<string> {
  return await invoke('switch_k8s_context_cmd', { name });
}

export async function getK8sNamespaces(): Promise<K8sNamespace[]> {
  return await invoke('get_k8s_namespaces_cmd');
}

export async function getK8sPods(namespace: string): Promise<K8sPod[]> {
  return await invoke('get_k8s_pods_cmd', { namespace });
}

export async function getK8sPodLogs(
  namespace: string,
  pod: string,
  container?: string,
  tail?: number,
): Promise<string> {
  return await invoke('get_k8s_pod_logs_cmd', { namespace, pod, container, tail });
}

export async function describeK8sResource(
  namespace: string,
  resourceType: string,
  name: string,
): Promise<string> {
  return await invoke('describe_k8s_resource_cmd', { namespace, resourceType, name });
}

export async function getK8sDeployments(namespace: string): Promise<K8sDeployment[]> {
  return await invoke('get_k8s_deployments_cmd', { namespace });
}

export async function getK8sServices(namespace: string): Promise<K8sService[]> {
  return await invoke('get_k8s_services_cmd', { namespace });
}

export async function deleteK8sResource(
  namespace: string,
  resourceType: string,
  name: string,
): Promise<string> {
  return await invoke('delete_k8s_resource_cmd', { namespace, resourceType, name });
}

export async function scaleK8sDeployment(
  namespace: string,
  name: string,
  replicas: number,
): Promise<string> {
  return await invoke('scale_k8s_deployment_cmd', { namespace, name, replicas });
}

export async function restartK8sDeployment(
  namespace: string,
  name: string,
): Promise<string> {
  return await invoke('restart_k8s_deployment_cmd', { namespace, name });
}

export async function startK8sExec(
  namespace: string,
  pod: string,
  container: string | undefined,
  shell: string,
): Promise<string> {
  return await invoke('start_k8s_exec_cmd', { namespace, pod, container, shell });
}

export async function writeK8sExecInput(
  sessionId: string,
  data: number[],
): Promise<void> {
  return await invoke('write_k8s_exec_input_cmd', { sessionId, data });
}

export async function stopK8sExec(sessionId: string): Promise<void> {
  return await invoke('stop_k8s_exec_cmd', { sessionId });
}
