<script lang="ts">
import {
  Network,
  Globe,
  Server,
  Waypoints,
} from "lucide-svelte";

import { Badge } from "$lib/components/ui/badge";
import { Skeleton } from "$lib/components/ui/skeleton";
import * as Table from "$lib/components/ui/table";

import type { K8sService } from "$lib/types/kubernetes";

interface Props {
  services: K8sService[];
  isLoading: boolean;
}

const { services, isLoading }: Props = $props();

function getTypeBadge(type: string) {
  switch (type) {
    case "LoadBalancer":
      return { class: "bg-blue-600 text-white", icon: Globe };
    case "NodePort":
      return { class: "bg-purple-600 text-white", icon: Server };
    case "ClusterIP":
      return { class: "bg-gray-500 text-white", icon: Network };
    case "ExternalName":
      return { class: "bg-orange-600 text-white", icon: Waypoints };
    default:
      return { class: "bg-gray-500 text-white", icon: Network };
  }
}

function formatPorts(service: K8sService): string {
  if (!service.ports || service.ports.length === 0) return "-";
  return service.ports
    .map((p) => {
      let s = `${p.port}`;
      if (p.target_port && p.target_port !== String(p.port)) {
        s += `:${p.target_port}`;
      }
      if (p.node_port) {
        s += `:${p.node_port}`;
      }
      s += `/${p.protocol}`;
      return s;
    })
    .join(", ");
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
{:else if services.length === 0}
  <div class="flex flex-col items-center justify-center py-12 text-center">
    <Network class="mb-4 h-12 w-12 text-muted-foreground/50" />
    <h3 class="mb-2 text-lg font-semibold">No services found</h3>
    <p class="text-sm text-muted-foreground max-w-md">
      No services exist in the selected namespace.
    </p>
  </div>
{:else}
  <div class="overflow-x-auto">
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head class="min-w-[200px]">Name</Table.Head>
          <Table.Head class="min-w-[120px]">Type</Table.Head>
          <Table.Head class="min-w-[130px]">Cluster IP</Table.Head>
          <Table.Head class="min-w-[130px]">External IP</Table.Head>
          <Table.Head class="min-w-[180px]">Ports</Table.Head>
          <Table.Head class="min-w-[80px]">Age</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each services as svc (svc.name)}
          {@const typeBadge = getTypeBadge(svc.service_type)}
          {@const TypeIcon = typeBadge.icon}
          <Table.Row class="group hover:bg-muted/50">
            <Table.Cell>
              <div class="flex items-center gap-3">
                <div class="flex h-8 w-8 items-center justify-center rounded-lg bg-muted transition-colors group-hover:bg-background">
                  <Network class="h-4 w-4" />
                </div>
                <div class="min-w-0 flex-1">
                  <div class="font-medium truncate text-sm" title={svc.name}>{svc.name}</div>
                  <div class="text-xs text-muted-foreground font-mono">{svc.namespace}</div>
                </div>
              </div>
            </Table.Cell>
            <Table.Cell>
              <Badge class="{typeBadge.class} gap-1 text-xs">
                <TypeIcon class="h-3 w-3" />
                {svc.service_type}
              </Badge>
            </Table.Cell>
            <Table.Cell>
              <span class="font-mono text-sm">{svc.cluster_ip || '-'}</span>
            </Table.Cell>
            <Table.Cell>
              <span class="font-mono text-sm">{svc.external_ip || '<none>'}</span>
            </Table.Cell>
            <Table.Cell>
              <span class="font-mono text-sm truncate" title={formatPorts(svc)}>
                {formatPorts(svc)}
              </span>
            </Table.Cell>
            <Table.Cell class="text-muted-foreground text-sm">{svc.age}</Table.Cell>
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  </div>
{/if}
