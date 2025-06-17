import { invoke } from '@tauri-apps/api/core';
import type {
  SwarmInfo,
  SwarmNode,
  SwarmService,
  SwarmStack,
} from '../types/swarm';

export async function getSwarmInfo(): Promise<SwarmInfo> {
  return await invoke('get_swarm_info_cmd');
}

export async function listSwarmNodes(): Promise<SwarmNode[]> {
  return await invoke('list_swarm_nodes_cmd');
}

export async function listSwarmServices(): Promise<SwarmService[]> {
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

export async function listStacks(): Promise<SwarmStack[]> {
  return await invoke('list_stacks_cmd');
}
