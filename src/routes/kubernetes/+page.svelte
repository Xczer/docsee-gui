<script lang="ts">
import {
	AlertCircle,
	AlertTriangle,
	ArrowUpDown,
	Box,
	Layers,
	Network,
	RefreshCw,
	Search,
} from "lucide-svelte";
import { onDestroy, onMount } from "svelte";

import * as Alert from "$lib/components/ui/alert";
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import * as Card from "$lib/components/ui/card";
import * as Dialog from "$lib/components/ui/dialog";
import { Input } from "$lib/components/ui/input";
import { Label } from "$lib/components/ui/label";
import * as Select from "$lib/components/ui/select";
import { Skeleton } from "$lib/components/ui/skeleton";
import * as Tabs from "$lib/components/ui/tabs";

import {
	DeploymentList,
	K8sContextSwitcher,
	PodList,
	PodLogsViewer,
	ResourceDescribe,
	ServiceList,
} from "$lib/components/kubernetes";

import { kubernetesStore } from "$lib/stores/kubernetes.svelte";
import type { K8sDeployment, K8sPod } from "$lib/types/kubernetes";
import { toast } from "svelte-sonner";

let activeTab = $state("pods");
let searchTerm = $state("");

let logsViewerOpen = $state(false);
let selectedPodForLogs = $state<K8sPod | null>(null);

let describeOpen = $state(false);
let describeResourceType = $state("");
let describeResourceName = $state("");

let scaleDialogOpen = $state(false);
let scaleDeploymentName = $state("");
let scaleReplicaCount = $state(1);

let deleteDialogOpen = $state(false);
let deleteResourceType = $state("");
let deleteResourceName = $state("");

const available = $derived(kubernetesStore.available);
const contexts = $derived(kubernetesStore.contexts);
const namespaces = $derived(kubernetesStore.namespaces);
const currentNamespace = $derived(kubernetesStore.currentNamespace);
const isLoading = $derived(kubernetesStore.isLoading);
const error = $derived(kubernetesStore.error);

const filteredPods = $derived.by(() => {
	const pods = kubernetesStore.pods;
	if (!searchTerm.trim()) return pods;
	const term = searchTerm.toLowerCase();
	return pods.filter(
		(p) =>
			p.name.toLowerCase().includes(term) ||
			p.status.toLowerCase().includes(term) ||
			p.node.toLowerCase().includes(term),
	);
});

const filteredDeployments = $derived.by(() => {
	const deps = kubernetesStore.deployments;
	if (!searchTerm.trim()) return deps;
	const term = searchTerm.toLowerCase();
	return deps.filter((d) => d.name.toLowerCase().includes(term));
});

const filteredServices = $derived.by(() => {
	const svcs = kubernetesStore.services;
	if (!searchTerm.trim()) return svcs;
	const term = searchTerm.toLowerCase();
	return svcs.filter(
		(s) =>
			s.name.toLowerCase().includes(term) ||
			s.service_type.toLowerCase().includes(term),
	);
});

const podCount = $derived(filteredPods.length);
const deploymentCount = $derived(filteredDeployments.length);
const serviceCount = $derived(filteredServices.length);

function handleNamespaceChange(ns: string) {
	kubernetesStore.setNamespace(ns);
}

async function handleRefresh() {
	await kubernetesStore.loadAllResources();
	toast.success("Resources refreshed");
}

async function handleContextSwitch(name: string): Promise<boolean> {
	return await kubernetesStore.switchContext(name);
}

function handleViewPodLogs(pod: K8sPod) {
	selectedPodForLogs = pod;
	logsViewerOpen = true;
}

function handleDescribePod(pod: K8sPod) {
	describeResourceType = "pod";
	describeResourceName = pod.name;
	describeOpen = true;
}

function handleDeletePod(pod: K8sPod) {
	deleteResourceType = "pod";
	deleteResourceName = pod.name;
	deleteDialogOpen = true;
}

function handleScaleDeployment(dep: K8sDeployment) {
	scaleDeploymentName = dep.name;
	scaleReplicaCount = dep.replicas;
	scaleDialogOpen = true;
}

function handleDescribeDeployment(dep: K8sDeployment) {
	describeResourceType = "deployment";
	describeResourceName = dep.name;
	describeOpen = true;
}

function handleDeleteDeployment(dep: K8sDeployment) {
	deleteResourceType = "deployment";
	deleteResourceName = dep.name;
	deleteDialogOpen = true;
}

async function handleRestartDeployment(dep: K8sDeployment) {
	try {
		await kubernetesStore.restartDeploy(dep.name);
		toast.success(`Restarting deployment: ${dep.name}`);
	} catch (e: any) {
		toast.error(
			`Failed to restart: ${typeof e === "string" ? e : e?.message || "Unknown error"}`,
		);
	}
}

async function handleScaleSubmit() {
	try {
		await kubernetesStore.scaleDeploy(scaleDeploymentName, scaleReplicaCount);
		toast.success(
			`Scaled ${scaleDeploymentName} to ${scaleReplicaCount} replicas`,
		);
		scaleDialogOpen = false;
	} catch (e: any) {
		toast.error(
			`Failed to scale: ${typeof e === "string" ? e : e?.message || "Unknown error"}`,
		);
	}
}

async function handleDeleteSubmit() {
	try {
		await kubernetesStore.deleteResource(
			deleteResourceType,
			deleteResourceName,
		);
		toast.success(`Deleted ${deleteResourceType} ${deleteResourceName}`);
		deleteDialogOpen = false;
	} catch (e: any) {
		toast.error(
			`Failed to delete: ${typeof e === "string" ? e : e?.message || "Unknown error"}`,
		);
	}
}

onMount(async () => {
	const isAvailable = await kubernetesStore.checkAvailability();
	if (isAvailable) {
		await kubernetesStore.loadContexts();
		await kubernetesStore.loadNamespaces();
		await kubernetesStore.loadAllResources();
		kubernetesStore.startAutoRefresh(15000);
	}
});

onDestroy(() => {
	kubernetesStore.cleanup();
});
</script>

<svelte:head>
  <title>Kubernetes - DocSee</title>
</svelte:head>

<div class="space-y-6">
  <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
    <div class="space-y-1">
      <h1 class="text-3xl font-bold tracking-tight">Kubernetes</h1>
      <p class="text-muted-foreground">
        Manage your Kubernetes cluster resources
      </p>
      {#if available}
        <div class="flex items-center gap-2 text-sm">
          <div class="h-2 w-2 rounded-full bg-green-500"></div>
          <span class="text-green-600">kubectl connected</span>
          {#if kubernetesStore.currentContext}
            <span class="text-muted-foreground">--</span>
            <span class="text-muted-foreground">{kubernetesStore.currentContext.name}</span>
          {/if}
        </div>
      {:else}
        <div class="flex items-center gap-2 text-sm">
          <div class="h-2 w-2 rounded-full bg-red-500"></div>
          <span class="text-red-600">kubectl not available</span>
        </div>
      {/if}
    </div>

    <div class="flex items-center gap-3">
      {#if available}
        <K8sContextSwitcher
          {contexts}
          onSwitch={handleContextSwitch}
          isLoading={isLoading}
        />
        <Button
          variant="outline"
          size="sm"
          onclick={handleRefresh}
          disabled={isLoading}
        >
          <RefreshCw class="mr-2 h-4 w-4 {isLoading ? 'animate-spin' : ''}" />
          Refresh
        </Button>
      {/if}
    </div>
  </div>

  {#if !available}
    <Alert.Root variant="destructive">
      <AlertTriangle class="h-4 w-4" />
      <Alert.Title>kubectl not found</Alert.Title>
      <Alert.Description>
        The kubectl command-line tool is not installed or not available in your PATH.
        Please install kubectl and ensure it is configured to connect to your cluster.
      </Alert.Description>
    </Alert.Root>
  {:else}
    {#if error}
      <Alert.Root variant="destructive">
        <AlertCircle class="h-4 w-4" />
        <Alert.Title>Error</Alert.Title>
        <Alert.Description>{error}</Alert.Description>
      </Alert.Root>
    {/if}

    <Card.Root>
      <Card.Content class="p-4">
        <div class="flex flex-col gap-4 sm:flex-row sm:items-center">
          <Select.Root
            type="single"
            value={currentNamespace}
            onValueChange={(v) => { if (v) handleNamespaceChange(v); }}
          >
            <Select.Trigger class="w-full sm:w-[220px]">
              <span class="truncate">
                Namespace: {currentNamespace}
              </span>
            </Select.Trigger>
            <Select.Content>
              {#each namespaces as ns (ns.name)}
                <Select.Item value={ns.name}>
                  <div class="flex items-center justify-between gap-2 w-full">
                    <span>{ns.name}</span>
                    <Badge variant="outline" class="text-xs">{ns.status}</Badge>
                  </div>
                </Select.Item>
              {/each}
            </Select.Content>
          </Select.Root>

          <div class="relative flex-1">
            <Search class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
            <Input
              placeholder="Search resources by name..."
              bind:value={searchTerm}
              class="pl-10"
            />
          </div>
        </div>
      </Card.Content>
    </Card.Root>

    <Card.Root>
      <Tabs.Root bind:value={activeTab}>
        <Card.Header class="pb-0">
          <Tabs.List class="w-full justify-start">
            <Tabs.Trigger value="pods" class="gap-2">
              <Box class="h-4 w-4" />
              Pods
              <Badge variant="secondary" class="ml-1 text-xs">{podCount}</Badge>
            </Tabs.Trigger>
            <Tabs.Trigger value="deployments" class="gap-2">
              <Layers class="h-4 w-4" />
              Deployments
              <Badge variant="secondary" class="ml-1 text-xs">{deploymentCount}</Badge>
            </Tabs.Trigger>
            <Tabs.Trigger value="services" class="gap-2">
              <Network class="h-4 w-4" />
              Services
              <Badge variant="secondary" class="ml-1 text-xs">{serviceCount}</Badge>
            </Tabs.Trigger>
          </Tabs.List>
        </Card.Header>

        <Card.Content class="p-0 pt-4">
          <Tabs.Content value="pods">
            <PodList
              pods={filteredPods}
              {isLoading}
              onViewLogs={handleViewPodLogs}
              onDescribe={handleDescribePod}
              onDelete={handleDeletePod}
            />
          </Tabs.Content>

          <Tabs.Content value="deployments">
            <DeploymentList
              deployments={filteredDeployments}
              {isLoading}
              onScale={handleScaleDeployment}
              onDescribe={handleDescribeDeployment}
              onDelete={handleDeleteDeployment}
              onRestart={handleRestartDeployment}
            />
          </Tabs.Content>

          <Tabs.Content value="services">
            <ServiceList
              services={filteredServices}
              {isLoading}
            />
          </Tabs.Content>
        </Card.Content>
      </Tabs.Root>
    </Card.Root>
  {/if}
</div>

{#if selectedPodForLogs}
  <PodLogsViewer
    pod={selectedPodForLogs}
    namespace={currentNamespace}
    open={logsViewerOpen}
    onOpenChange={(open) => {
      logsViewerOpen = open;
      if (!open) {
        selectedPodForLogs = null;
      }
    }}
  />
{/if}

{#if describeResourceName}
  <ResourceDescribe
    namespace={currentNamespace}
    resourceType={describeResourceType}
    resourceName={describeResourceName}
    open={describeOpen}
    onOpenChange={(open) => {
      describeOpen = open;
      if (!open) {
        describeResourceName = "";
        describeResourceType = "";
      }
    }}
  />
{/if}

<Dialog.Root bind:open={scaleDialogOpen}>
  <Dialog.Content class="sm:max-w-[425px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <ArrowUpDown class="h-5 w-5" />
        Scale Deployment
      </Dialog.Title>
      <Dialog.Description>
        Set the number of replicas for <span class="font-medium">{scaleDeploymentName}</span>
      </Dialog.Description>
    </Dialog.Header>
    <div class="grid gap-4 py-4">
      <div class="grid grid-cols-4 items-center gap-4">
        <Label class="text-right">Replicas</Label>
        <Input
          type="number"
          min="0"
          max="100"
          bind:value={scaleReplicaCount}
          class="col-span-3"
        />
      </div>
    </div>
    <Dialog.Footer>
      <Button variant="outline" onclick={() => (scaleDialogOpen = false)}>
        Cancel
      </Button>
      <Button onclick={handleScaleSubmit}>
        Scale
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={deleteDialogOpen}>
  <Dialog.Content class="sm:max-w-[425px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2 text-destructive">
        <AlertTriangle class="h-5 w-5" />
        Delete Resource
      </Dialog.Title>
      <Dialog.Description>
        Are you sure you want to delete {deleteResourceType}
        <span class="font-medium">{deleteResourceName}</span>?
        This action cannot be undone.
      </Dialog.Description>
    </Dialog.Header>
    <Dialog.Footer>
      <Button variant="outline" onclick={() => (deleteDialogOpen = false)}>
        Cancel
      </Button>
      <Button variant="destructive" onclick={handleDeleteSubmit}>
        Delete
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
