<script lang="ts">
  import {
    Server,
    Shield,
    CheckCircle2,
    AlertCircle,
    Cpu,
    Monitor,
  } from "lucide-svelte";

  import { Badge } from "$lib/components/ui/badge";
  import * as Card from "$lib/components/ui/card";
  import * as Table from "$lib/components/ui/table";
  import { Skeleton } from "$lib/components/ui/skeleton";

  import type { SwarmNode } from "$lib/types/swarm";

  interface Props {
    nodes: SwarmNode[];
    isLoading: boolean;
  }

  const { nodes, isLoading }: Props = $props();

  function getStatusVariant(status: string): "default" | "secondary" | "destructive" | "outline" {
    const lower = status.toLowerCase();
    if (lower.includes("ready")) return "default";
    if (lower.includes("down")) return "destructive";
    return "secondary";
  }

  function getAvailabilityVariant(availability: string): "default" | "secondary" | "destructive" | "outline" {
    const lower = availability.toLowerCase();
    if (lower.includes("active")) return "default";
    if (lower.includes("drain")) return "destructive";
    if (lower.includes("pause")) return "secondary";
    return "outline";
  }

  function getRoleVariant(role: string): "default" | "secondary" | "destructive" | "outline" {
    const lower = role.toLowerCase();
    if (lower.includes("manager")) return "default";
    return "secondary";
  }
</script>

<Card.Root>
  <Card.Header>
    <Card.Title class="flex items-center gap-2">
      <Server class="h-5 w-5" />
      Nodes ({nodes.length})
    </Card.Title>
    <Card.Description>Swarm cluster nodes</Card.Description>
  </Card.Header>
  <Card.Content>
    {#if isLoading}
      <div class="space-y-2">
        {#each Array(3) as _}
          <Skeleton class="h-12 w-full" />
        {/each}
      </div>
    {:else if nodes.length === 0}
      <div class="flex flex-col items-center justify-center py-8 text-muted-foreground">
        <Server class="h-12 w-12 mb-2 opacity-50" />
        <p>No nodes found</p>
      </div>
    {:else}
      <Table.Root>
        <Table.Header>
          <Table.Row>
            <Table.Head>Hostname</Table.Head>
            <Table.Head>Status</Table.Head>
            <Table.Head>Availability</Table.Head>
            <Table.Head>Role</Table.Head>
            <Table.Head>Engine</Table.Head>
            <Table.Head>IP Address</Table.Head>
            <Table.Head>OS / Arch</Table.Head>
          </Table.Row>
        </Table.Header>
        <Table.Body>
          {#each nodes as node (node.id)}
            <Table.Row>
              <Table.Cell class="font-medium">
                <div class="flex items-center gap-2">
                  <Monitor class="h-4 w-4 text-muted-foreground" />
                  {node.hostname}
                </div>
              </Table.Cell>
              <Table.Cell>
                <Badge variant={getStatusVariant(node.status)}>
                  {#if node.status.toLowerCase().includes("ready")}
                    <CheckCircle2 class="h-3 w-3 mr-1" />
                  {:else}
                    <AlertCircle class="h-3 w-3 mr-1" />
                  {/if}
                  {node.status}
                </Badge>
              </Table.Cell>
              <Table.Cell>
                <Badge variant={getAvailabilityVariant(node.availability)}>
                  {node.availability}
                </Badge>
              </Table.Cell>
              <Table.Cell>
                <Badge variant={getRoleVariant(node.role)}>
                  {#if node.role.toLowerCase().includes("manager")}
                    <Shield class="h-3 w-3 mr-1" />
                  {/if}
                  {node.role}
                </Badge>
              </Table.Cell>
              <Table.Cell>
                <span class="text-sm text-muted-foreground">{node.engine_version}</span>
              </Table.Cell>
              <Table.Cell>
                <code class="text-xs bg-muted px-1.5 py-0.5 rounded">{node.ip_address}</code>
              </Table.Cell>
              <Table.Cell>
                <div class="flex items-center gap-1 text-sm text-muted-foreground">
                  <Cpu class="h-3 w-3" />
                  {node.os}/{node.architecture}
                </div>
              </Table.Cell>
            </Table.Row>
          {/each}
        </Table.Body>
      </Table.Root>
    {/if}
  </Card.Content>
</Card.Root>
