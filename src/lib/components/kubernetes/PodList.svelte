<script lang="ts">
import {
  Box,
  FileText,
  Info,
  MoreHorizontal,
  Trash2,
  AlertCircle,
  CheckCircle2,
  Clock,
  XCircle,
  RefreshCw,
} from "lucide-svelte";

import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
import { Skeleton } from "$lib/components/ui/skeleton";
import * as Table from "$lib/components/ui/table";

import type { K8sPod } from "$lib/types/kubernetes";

interface Props {
  pods: K8sPod[];
  isLoading: boolean;
  onViewLogs: (pod: K8sPod) => void;
  onDescribe: (pod: K8sPod) => void;
  onDelete: (pod: K8sPod) => void;
}

const { pods, isLoading, onViewLogs, onDescribe, onDelete }: Props = $props();

function getStatusBadge(status: string) {
  switch (status.toLowerCase()) {
    case "running":
      return { class: "bg-green-600 text-white hover:bg-green-700", icon: CheckCircle2 };
    case "succeeded":
      return { class: "bg-blue-600 text-white hover:bg-blue-700", icon: CheckCircle2 };
    case "pending":
      return { class: "bg-yellow-600 text-white hover:bg-yellow-700", icon: Clock };
    case "failed":
      return { class: "bg-red-600 text-white hover:bg-red-700", icon: XCircle };
    case "unknown":
      return { class: "bg-gray-500 text-white hover:bg-gray-600", icon: AlertCircle };
    default:
      return { class: "bg-gray-500 text-white hover:bg-gray-600", icon: AlertCircle };
  }
}
</script>

{#if isLoading}
  <div class="p-6 space-y-4">
    {#each Array(4) as _}
      <div class="flex items-center space-x-4">
        <Skeleton class="h-10 w-10 rounded-lg" />
        <div class="flex-1 space-y-2">
          <Skeleton class="h-4 w-[200px]" />
          <Skeleton class="h-3 w-[300px]" />
        </div>
        <Skeleton class="h-6 w-16 rounded-full" />
      </div>
    {/each}
  </div>
{:else if pods.length === 0}
  <div class="flex flex-col items-center justify-center py-12 text-center">
    <Box class="mb-4 h-12 w-12 text-muted-foreground/50" />
    <h3 class="mb-2 text-lg font-semibold">No pods found</h3>
    <p class="text-sm text-muted-foreground max-w-md">
      No pods are running in the selected namespace.
    </p>
  </div>
{:else}
  <div class="overflow-x-auto">
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head class="min-w-[200px]">Name</Table.Head>
          <Table.Head class="min-w-[80px]">Ready</Table.Head>
          <Table.Head class="min-w-[100px]">Status</Table.Head>
          <Table.Head class="min-w-[80px]">Restarts</Table.Head>
          <Table.Head class="min-w-[80px]">Age</Table.Head>
          <Table.Head class="min-w-[140px]">Node</Table.Head>
          <Table.Head class="min-w-[120px]">IP</Table.Head>
          <Table.Head class="w-[80px] text-right">Actions</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each pods as pod (pod.name)}
          {@const badge = getStatusBadge(pod.status)}
          {@const StatusIcon = badge.icon}
          <Table.Row class="group hover:bg-muted/50">
            <Table.Cell>
              <div class="flex items-center gap-3">
                <div class="flex h-8 w-8 items-center justify-center rounded-lg bg-muted transition-colors group-hover:bg-background">
                  <Box class="h-4 w-4" />
                </div>
                <div class="min-w-0 flex-1">
                  <div class="font-medium truncate text-sm" title={pod.name}>{pod.name}</div>
                  <div class="text-xs text-muted-foreground font-mono truncate">
                    {pod.containers.map((c) => c.image.split('/').pop()?.split(':')[0] || c.image).join(', ')}
                  </div>
                </div>
              </div>
            </Table.Cell>
            <Table.Cell>
              <span class="font-mono text-sm">{pod.ready}</span>
            </Table.Cell>
            <Table.Cell>
              <Badge class="{badge.class} gap-1 text-xs">
                <StatusIcon class="h-3 w-3" />
                {pod.status}
              </Badge>
            </Table.Cell>
            <Table.Cell>
              <span class="font-mono text-sm {pod.restarts > 5 ? 'text-red-500 font-bold' : pod.restarts > 0 ? 'text-yellow-600' : ''}">
                {pod.restarts}
              </span>
            </Table.Cell>
            <Table.Cell class="text-muted-foreground text-sm">{pod.age}</Table.Cell>
            <Table.Cell>
              <span class="text-sm font-mono truncate" title={pod.node}>{pod.node || '-'}</span>
            </Table.Cell>
            <Table.Cell>
              <span class="text-sm font-mono">{pod.ip || '-'}</span>
            </Table.Cell>
            <Table.Cell class="text-right">
              <DropdownMenu.Root>
                <DropdownMenu.Trigger>
                  <Button variant="ghost" size="icon" class="h-8 w-8">
                    <MoreHorizontal class="h-4 w-4" />
                  </Button>
                </DropdownMenu.Trigger>
                <DropdownMenu.Content align="end" class="w-[140px]">
                  <DropdownMenu.Item onclick={() => onViewLogs(pod)}>
                    <FileText class="mr-2 h-4 w-4" /> Logs
                  </DropdownMenu.Item>
                  <DropdownMenu.Item onclick={() => onDescribe(pod)}>
                    <Info class="mr-2 h-4 w-4" /> Describe
                  </DropdownMenu.Item>
                  <DropdownMenu.Separator />
                  <DropdownMenu.Item
                    class="text-destructive focus:text-destructive"
                    onclick={() => onDelete(pod)}
                  >
                    <Trash2 class="mr-2 h-4 w-4" /> Delete
                  </DropdownMenu.Item>
                </DropdownMenu.Content>
              </DropdownMenu.Root>
            </Table.Cell>
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  </div>
{/if}
