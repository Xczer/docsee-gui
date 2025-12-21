<script lang="ts">
import {
	AlertCircle,
	Info,
	Layers,
	Network,
	RefreshCw,
	Rocket,
	Server,
	Shield,
} from "lucide-svelte";
import { onDestroy, onMount } from "svelte";

import * as Alert from "$lib/components/ui/alert";
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import * as Card from "$lib/components/ui/card";
import { Separator } from "$lib/components/ui/separator";
import { Skeleton } from "$lib/components/ui/skeleton";
import * as Tabs from "$lib/components/ui/tabs";

import {
	ServiceLogsViewer,
	StackDeployDialog,
	SwarmNodeList,
	SwarmServiceList,
} from "$lib/components/swarm";
import { dockerStore } from "$lib/stores/docker.svelte";
import { swarmStore } from "$lib/stores/swarm.svelte";
import type { SwarmService, SwarmStack } from "$lib/types/swarm";
import { toast } from "svelte-sonner";

let activeTab = $state("services");
let deployDialogOpen = $state(false);
let logsViewerOpen = $state(false);
let selectedServiceForLogs = $state<SwarmService | null>(null);
let refreshInterval: ReturnType<typeof setInterval> | null = null;

const isActive = $derived(swarmStore.active);
const info = $derived(swarmStore.info);
const nodes = $derived(swarmStore.nodes);
const services = $derived(swarmStore.services);
const stacks = $derived(swarmStore.stacks);
const isLoading = $derived(swarmStore.isLoading);
const error = $derived(swarmStore.error);
const connectionStatus = $derived(dockerStore.connectionStatus);

function openLogsViewer(service: SwarmService) {
	selectedServiceForLogs = service;
	logsViewerOpen = true;
}

async function handleRemoveStack(stackName: string) {
	try {
		await swarmStore.removeStack(stackName);
		toast.success(`Stack "${stackName}" removed`);
	} catch (err: any) {
		const msg =
			typeof err === "string" ? err : err?.message || "Failed to remove stack";
		toast.error(msg);
	}
}

async function refresh() {
	await swarmStore.loadAll();
}

onMount(async () => {
	await refresh();
	refreshInterval = setInterval(refresh, 15000);
});

onDestroy(() => {
	if (refreshInterval) {
		clearInterval(refreshInterval);
		refreshInterval = null;
	}
});
</script>

<div class="flex flex-col gap-6 p-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-3xl font-bold tracking-tight flex items-center gap-2">
        <Network class="h-8 w-8" />
        Swarm
      </h1>
      <p class="text-muted-foreground mt-1">Docker Swarm cluster management</p>
    </div>
    <div class="flex items-center gap-2">
      <Button variant="outline" size="sm" onclick={refresh} disabled={isLoading}>
        <RefreshCw class="h-4 w-4 mr-2 {isLoading ? 'animate-spin' : ''}" />
        Refresh
      </Button>
      {#if isActive}
        <Button size="sm" onclick={() => { deployDialogOpen = true; }}>
          <Rocket class="h-4 w-4 mr-2" />
          Deploy Stack
        </Button>
      {/if}
    </div>
  </div>

  {#if !connectionStatus?.connected}
    <Alert.Root variant="destructive">
      <AlertCircle class="h-4 w-4" />
      <Alert.Title>Not Connected</Alert.Title>
      <Alert.Description>
        Docker daemon is not connected. Please check your Docker installation.
      </Alert.Description>
    </Alert.Root>
  {:else if !isActive}
    <div class="flex flex-col items-center justify-center py-20">
      <Network class="h-16 w-16 text-muted-foreground/50 mb-4" />
      <h2 class="text-xl font-semibold mb-2">Swarm Not Active</h2>
      <p class="text-muted-foreground text-center max-w-md mb-6">
        This Docker host is not part of a Swarm cluster. Initialize a swarm or join an existing one to manage services, nodes, and stacks.
      </p>
      <div class="bg-muted rounded-lg p-4 max-w-md w-full">
        <p class="text-sm font-medium mb-2">Initialize a new swarm:</p>
        <code class="text-xs bg-background px-2 py-1 rounded block">
          docker swarm init
        </code>
        <p class="text-sm font-medium mt-3 mb-2">Or join an existing swarm:</p>
        <code class="text-xs bg-background px-2 py-1 rounded block">
          docker swarm join --token &lt;token&gt; &lt;manager-ip&gt;:2377
        </code>
      </div>
    </div>
  {:else}
    {#if info}
      <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
        <Card.Root>
          <Card.Content class="pt-6">
            <div class="flex items-center gap-3">
              <div class="p-2 bg-primary/10 rounded-lg">
                <Info class="h-5 w-5 text-primary" />
              </div>
              <div>
                <p class="text-sm text-muted-foreground">Swarm ID</p>
                <p class="font-mono text-xs" title={info.id}>
                  {info.id.substring(0, 12)}...
                </p>
              </div>
            </div>
          </Card.Content>
        </Card.Root>

        <Card.Root>
          <Card.Content class="pt-6">
            <div class="flex items-center gap-3">
              <div class="p-2 bg-primary/10 rounded-lg">
                <Server class="h-5 w-5 text-primary" />
              </div>
              <div>
                <p class="text-sm text-muted-foreground">Nodes</p>
                <p class="text-2xl font-bold">{info.nodes}</p>
              </div>
            </div>
          </Card.Content>
        </Card.Root>

        <Card.Root>
          <Card.Content class="pt-6">
            <div class="flex items-center gap-3">
              <div class="p-2 bg-primary/10 rounded-lg">
                <Shield class="h-5 w-5 text-primary" />
              </div>
              <div>
                <p class="text-sm text-muted-foreground">Managers</p>
                <p class="text-2xl font-bold">{info.managers}</p>
              </div>
            </div>
          </Card.Content>
        </Card.Root>

        <Card.Root>
          <Card.Content class="pt-6">
            <div class="flex items-center gap-3">
              <div class="p-2 bg-primary/10 rounded-lg">
                <Layers class="h-5 w-5 text-primary" />
              </div>
              <div>
                <p class="text-sm text-muted-foreground">Services</p>
                <p class="text-2xl font-bold">{services.length}</p>
              </div>
            </div>
          </Card.Content>
        </Card.Root>
      </div>
    {/if}

    {#if error}
      <Alert.Root variant="destructive">
        <AlertCircle class="h-4 w-4" />
        <Alert.Title>Error</Alert.Title>
        <Alert.Description>{error}</Alert.Description>
      </Alert.Root>
    {/if}

    <Tabs.Root bind:value={activeTab}>
      <Tabs.List>
        <Tabs.Trigger value="services">
          <Layers class="h-4 w-4 mr-2" />
          Services
          <Badge variant="secondary" class="ml-2">{services.length}</Badge>
        </Tabs.Trigger>
        <Tabs.Trigger value="nodes">
          <Server class="h-4 w-4 mr-2" />
          Nodes
          <Badge variant="secondary" class="ml-2">{nodes.length}</Badge>
        </Tabs.Trigger>
        <Tabs.Trigger value="stacks">
          <Rocket class="h-4 w-4 mr-2" />
          Stacks
          <Badge variant="secondary" class="ml-2">{stacks.length}</Badge>
        </Tabs.Trigger>
      </Tabs.List>

      <Tabs.Content value="services" class="mt-4">
        <SwarmServiceList
          {services}
          {isLoading}
          onViewLogs={openLogsViewer}
        />
      </Tabs.Content>

      <Tabs.Content value="nodes" class="mt-4">
        <SwarmNodeList {nodes} {isLoading} />
      </Tabs.Content>

      <Tabs.Content value="stacks" class="mt-4">
        <Card.Root>
          <Card.Header>
            <Card.Title class="flex items-center gap-2">
              <Rocket class="h-5 w-5" />
              Stacks ({stacks.length})
            </Card.Title>
            <Card.Description>Deployed stack applications</Card.Description>
          </Card.Header>
          <Card.Content>
            {#if isLoading}
              <div class="space-y-2">
                {#each Array(3) as _}
                  <Skeleton class="h-12 w-full" />
                {/each}
              </div>
            {:else if stacks.length === 0}
              <div class="flex flex-col items-center justify-center py-8 text-muted-foreground">
                <Rocket class="h-12 w-12 mb-2 opacity-50" />
                <p>No stacks deployed</p>
                <Button
                  variant="outline"
                  size="sm"
                  class="mt-3"
                  onclick={() => { deployDialogOpen = true; }}
                >
                  Deploy a Stack
                </Button>
              </div>
            {:else}
              <div class="space-y-3">
                {#each stacks as stack (stack.name)}
                  <div class="flex items-center justify-between p-3 border rounded-lg">
                    <div class="flex items-center gap-3">
                      <div class="p-2 bg-muted rounded-lg">
                        <Rocket class="h-4 w-4" />
                      </div>
                      <div>
                        <p class="font-medium">{stack.name}</p>
                        <p class="text-sm text-muted-foreground">
                          {stack.services} service{stack.services !== 1 ? "s" : ""}
                          <span class="mx-1">-</span>
                          <Badge variant="outline" class="text-xs">{stack.orchestrator}</Badge>
                        </p>
                      </div>
                    </div>
                    <Button
                      variant="destructive"
                      size="sm"
                      onclick={() => handleRemoveStack(stack.name)}
                    >
                      Remove
                    </Button>
                  </div>
                {/each}
              </div>
            {/if}
          </Card.Content>
        </Card.Root>
      </Tabs.Content>
    </Tabs.Root>
  {/if}
</div>

<StackDeployDialog
  open={deployDialogOpen}
  onOpenChange={(v) => { deployDialogOpen = v; }}
/>

{#if selectedServiceForLogs}
  <ServiceLogsViewer
    serviceId={selectedServiceForLogs.id}
    serviceName={selectedServiceForLogs.name}
    open={logsViewerOpen}
    onOpenChange={(v) => {
      logsViewerOpen = v;
      if (!v) selectedServiceForLogs = null;
    }}
  />
{/if}
