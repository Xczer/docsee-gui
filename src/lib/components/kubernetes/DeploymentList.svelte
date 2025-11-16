<script lang="ts">
import {
  Layers,
  Info,
  MoreHorizontal,
  Trash2,
  ArrowUpDown,
  CheckCircle2,
  AlertCircle,
  RotateCcw,
} from "lucide-svelte";

import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
import { Skeleton } from "$lib/components/ui/skeleton";
import * as Table from "$lib/components/ui/table";

import type { K8sDeployment } from "$lib/types/kubernetes";

interface Props {
  deployments: K8sDeployment[];
  isLoading: boolean;
  onScale: (deployment: K8sDeployment) => void;
  onDescribe: (deployment: K8sDeployment) => void;
  onDelete: (deployment: K8sDeployment) => void;
  onRestart: (deployment: K8sDeployment) => void;
}

const { deployments, isLoading, onScale, onDescribe, onDelete, onRestart }: Props = $props();

function getReadinessStatus(dep: K8sDeployment) {
  if (dep.ready_replicas === dep.replicas && dep.replicas > 0) {
    return { class: "bg-green-600 text-white", label: "Ready", icon: CheckCircle2 };
  }
  if (dep.ready_replicas > 0) {
    return { class: "bg-yellow-600 text-white", label: "Partial", icon: AlertCircle };
  }
  if (dep.replicas === 0) {
    return { class: "bg-gray-500 text-white", label: "Scaled Down", icon: AlertCircle };
  }
  return { class: "bg-red-600 text-white", label: "Not Ready", icon: AlertCircle };
}
</script>

{#if isLoading}
  <div class="p-6 space-y-4">
    {#each Array(3) as _}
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
{:else if deployments.length === 0}
  <div class="flex flex-col items-center justify-center py-12 text-center">
    <Layers class="mb-4 h-12 w-12 text-muted-foreground/50" />
    <h3 class="mb-2 text-lg font-semibold">No deployments found</h3>
    <p class="text-sm text-muted-foreground max-w-md">
      No deployments exist in the selected namespace.
    </p>
  </div>
{:else}
  <div class="overflow-x-auto">
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head class="min-w-[200px]">Name</Table.Head>
          <Table.Head class="min-w-[100px]">Status</Table.Head>
          <Table.Head class="min-w-[100px]">Ready</Table.Head>
          <Table.Head class="min-w-[100px]">Available</Table.Head>
          <Table.Head class="min-w-[100px]">Strategy</Table.Head>
          <Table.Head class="min-w-[80px]">Age</Table.Head>
          <Table.Head class="w-[80px] text-right">Actions</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each deployments as dep (dep.name)}
          {@const readiness = getReadinessStatus(dep)}
          {@const ReadinessIcon = readiness.icon}
          <Table.Row class="group hover:bg-muted/50">
            <Table.Cell>
              <div class="flex items-center gap-3">
                <div class="flex h-8 w-8 items-center justify-center rounded-lg bg-muted transition-colors group-hover:bg-background">
                  <Layers class="h-4 w-4" />
                </div>
                <div class="min-w-0 flex-1">
                  <div class="font-medium truncate text-sm" title={dep.name}>{dep.name}</div>
                  <div class="text-xs text-muted-foreground font-mono">{dep.namespace}</div>
                </div>
              </div>
            </Table.Cell>
            <Table.Cell>
              <Badge class="{readiness.class} gap-1 text-xs">
                <ReadinessIcon class="h-3 w-3" />
                {readiness.label}
              </Badge>
            </Table.Cell>
            <Table.Cell>
              <span class="font-mono text-sm">{dep.ready_replicas}/{dep.replicas}</span>
            </Table.Cell>
            <Table.Cell>
              <span class="font-mono text-sm">{dep.available_replicas}</span>
            </Table.Cell>
            <Table.Cell>
              <Badge variant="outline" class="text-xs">{dep.strategy}</Badge>
            </Table.Cell>
            <Table.Cell class="text-muted-foreground text-sm">{dep.age}</Table.Cell>
            <Table.Cell class="text-right">
              <DropdownMenu.Root>
                <DropdownMenu.Trigger>
                  <Button variant="ghost" size="icon" class="h-8 w-8">
                    <MoreHorizontal class="h-4 w-4" />
                  </Button>
                </DropdownMenu.Trigger>
                <DropdownMenu.Content align="end" class="w-[160px]">
                  <DropdownMenu.Item onclick={() => onScale(dep)}>
                    <ArrowUpDown class="mr-2 h-4 w-4" /> Scale
                  </DropdownMenu.Item>
                  <DropdownMenu.Item onclick={() => onRestart(dep)}>
                    <RotateCcw class="mr-2 h-4 w-4" /> Restart
                  </DropdownMenu.Item>
                  <DropdownMenu.Item onclick={() => onDescribe(dep)}>
                    <Info class="mr-2 h-4 w-4" /> Describe
                  </DropdownMenu.Item>
                  <DropdownMenu.Separator />
                  <DropdownMenu.Item
                    class="text-destructive focus:text-destructive"
                    onclick={() => onDelete(dep)}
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
