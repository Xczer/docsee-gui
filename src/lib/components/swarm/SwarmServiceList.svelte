<script lang="ts">
  import {
    Layers,
    RefreshCw,
    ScrollText,
    Settings,
    ArrowUpDown,
  } from "lucide-svelte";

  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import * as Table from "$lib/components/ui/table";
  import { Skeleton } from "$lib/components/ui/skeleton";

  import { swarmStore } from "$lib/stores/swarm.svelte";
  import type { SwarmService } from "$lib/types/swarm";
  import { toast } from "svelte-sonner";

  interface Props {
    services: SwarmService[];
    isLoading: boolean;
    onViewLogs: (service: SwarmService) => void;
  }

  const { services, isLoading, onViewLogs }: Props = $props();

  let scaleDialogOpen = $state(false);
  let scaleTarget = $state<SwarmService | null>(null);
  let scaleReplicas = $state(1);
  let isScaling = $state(false);

  function openScaleDialog(service: SwarmService) {
    scaleTarget = service;
    scaleReplicas = service.replicas;
    scaleDialogOpen = true;
  }

  async function handleScale() {
    if (!scaleTarget) return;
    try {
      isScaling = true;
      await swarmStore.scaleService(scaleTarget.id, scaleReplicas);
      toast.success(`Scaled "${scaleTarget.name}" to ${scaleReplicas} replicas`);
      scaleDialogOpen = false;
      scaleTarget = null;
    } catch (err: any) {
      console.error("Failed to scale service:", err);
      const msg = typeof err === "string" ? err : err?.message || "Failed to scale service";
      toast.error(msg);
    } finally {
      isScaling = false;
    }
  }

  function formatPorts(service: SwarmService): string {
    if (!service.ports || service.ports.length === 0) return "-";
    return service.ports
      .map((p) => `${p.published_port}:${p.target_port}/${p.protocol.toLowerCase()}`)
      .join(", ");
  }

  function formatDate(dateStr: string): string {
    if (!dateStr) return "-";
    try {
      const date = new Date(dateStr);
      return date.toLocaleString();
    } catch {
      return dateStr;
    }
  }

  function truncateImage(image: string): string {
    // chop off the @sha256:... part, too long to show
    const atIdx = image.indexOf("@");
    if (atIdx > 0) return image.substring(0, atIdx);
    return image;
  }
</script>

<Card.Root>
  <Card.Header>
    <Card.Title class="flex items-center gap-2">
      <Layers class="h-5 w-5" />
      Services ({services.length})
    </Card.Title>
    <Card.Description>Swarm services and their replica status</Card.Description>
  </Card.Header>
  <Card.Content>
    {#if isLoading}
      <div class="space-y-2">
        {#each Array(3) as _}
          <Skeleton class="h-12 w-full" />
        {/each}
      </div>
    {:else if services.length === 0}
      <div class="flex flex-col items-center justify-center py-8 text-muted-foreground">
        <Layers class="h-12 w-12 mb-2 opacity-50" />
        <p>No services found</p>
      </div>
    {:else}
      <Table.Root>
        <Table.Header>
          <Table.Row>
            <Table.Head>Name</Table.Head>
            <Table.Head>Mode</Table.Head>
            <Table.Head>Replicas</Table.Head>
            <Table.Head>Image</Table.Head>
            <Table.Head>Ports</Table.Head>
            <Table.Head>Updated</Table.Head>
            <Table.Head class="text-right">Actions</Table.Head>
          </Table.Row>
        </Table.Header>
        <Table.Body>
          {#each services as service (service.id)}
            <Table.Row>
              <Table.Cell class="font-medium">
                <div class="flex items-center gap-2">
                  <Layers class="h-4 w-4 text-muted-foreground" />
                  {service.name}
                </div>
              </Table.Cell>
              <Table.Cell>
                <Badge variant="outline">{service.mode}</Badge>
              </Table.Cell>
              <Table.Cell>
                <div class="flex items-center gap-1">
                  {#if service.mode === "replicated"}
                    <Badge
                      variant={service.replicas_running === service.replicas ? "default" : "destructive"}
                    >
                      {service.replicas_running}/{service.replicas}
                    </Badge>
                  {:else}
                    <Badge variant="secondary">global</Badge>
                  {/if}
                </div>
              </Table.Cell>
              <Table.Cell>
                <code class="text-xs bg-muted px-1.5 py-0.5 rounded" title={service.image}>
                  {truncateImage(service.image)}
                </code>
              </Table.Cell>
              <Table.Cell>
                <span class="text-sm text-muted-foreground">{formatPorts(service)}</span>
              </Table.Cell>
              <Table.Cell>
                <span class="text-sm text-muted-foreground">{formatDate(service.updated_at)}</span>
              </Table.Cell>
              <Table.Cell class="text-right">
                <div class="flex items-center justify-end gap-1">
                  {#if service.mode === "replicated"}
                    <Button
                      variant="ghost"
                      size="icon"
                      title="Scale service"
                      onclick={() => openScaleDialog(service)}
                    >
                      <ArrowUpDown class="h-4 w-4" />
                    </Button>
                  {/if}
                  <Button
                    variant="ghost"
                    size="icon"
                    title="View logs"
                    onclick={() => onViewLogs(service)}
                  >
                    <ScrollText class="h-4 w-4" />
                  </Button>
                </div>
              </Table.Cell>
            </Table.Row>
          {/each}
        </Table.Body>
      </Table.Root>
    {/if}
  </Card.Content>
</Card.Root>

<!-- Scale Dialog -->
<Dialog.Root bind:open={scaleDialogOpen}>
  <Dialog.Content class="sm:max-w-[400px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <ArrowUpDown class="h-5 w-5" />
        Scale Service
      </Dialog.Title>
      <Dialog.Description>
        {#if scaleTarget}
          Adjust the number of replicas for "{scaleTarget.name}"
        {/if}
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      {#if scaleTarget}
        <div class="text-sm text-muted-foreground">
          Current replicas: {scaleTarget.replicas_running}/{scaleTarget.replicas}
        </div>
      {/if}
      <div class="space-y-2">
        <Label for="replicas">Replicas</Label>
        <Input
          id="replicas"
          type="number"
          min="0"
          max="100"
          bind:value={scaleReplicas}
        />
      </div>
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => { scaleDialogOpen = false; }}>
        Cancel
      </Button>
      <Button onclick={handleScale} disabled={isScaling}>
        {#if isScaling}
          <RefreshCw class="h-4 w-4 mr-2 animate-spin" />
          Scaling...
        {:else}
          Scale
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
