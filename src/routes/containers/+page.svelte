<script lang="ts">
import {
	Activity,
	AlertCircle,
	CheckCircle2,
	Clock,
	Container,
	Download,
	FileText,
	Filter,
	FolderOpen,
	FolderSearch,
	HeartPulse,
	Layers,
	LayoutList,
	MoreHorizontal,
	Pause,
	Pencil,
	Play,
	Plus,
	RefreshCw,
	RotateCcw,
	Search,
	Settings,
	Square,
	StopCircle,
	Terminal,
	Trash2,
	Video,
} from "lucide-svelte";
import { onDestroy, onMount } from "svelte";
import { _ } from "svelte-i18n";

import * as Alert from "$lib/components/ui/alert";
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import * as Card from "$lib/components/ui/card";
import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
import { Input } from "$lib/components/ui/input";
import * as Select from "$lib/components/ui/select";
import { Separator } from "$lib/components/ui/separator";
import { Skeleton } from "$lib/components/ui/skeleton";
import * as Table from "$lib/components/ui/table";

import {
	ComposeEditor,
	ContainerFsChanges,
	ContainerInspect,
	CreateContainerDialog,
	FileBrowser,
	LogsViewer,
	RecordingsBrowser,
	RestartPolicyEditor,
	ShellAccess,
	StatsViewer,
} from "$lib/components/containers";
import {
	composeDown,
	composeRestart,
	composeUp,
	listComposeProjects,
} from "$lib/services/tauri-commands";
import { containersStore } from "$lib/stores/containers.svelte";
import { dockerStore } from "$lib/stores/docker.svelte";
import type { Container as ContainerType } from "$lib/types/container";
import { toast } from "svelte-sonner";

let searchTerm = $state("");
let statusFilter = $state<string>("all");
let sortBy = $state("name");
let logsViewerOpen = $state(false);
let selectedContainerForLogs = $state<ContainerType | null>(null);
let statsViewerOpen = $state(false);
let selectedContainerForStats = $state<ContainerType | null>(null);
let shellAccessOpen = $state(false);
let selectedContainerForShell = $state<ContainerType | null>(null);
let createContainerOpen = $state(false);
let inspectOpen = $state(false);
let selectedContainerForInspect = $state<ContainerType | null>(null);
let fileBrowserOpen = $state(false);
let selectedContainerForFileBrowser = $state<ContainerType | null>(null);
let viewMode = $state<"list" | "compose">("list");
let composeOperationInProgress = $state<string | null>(null);
let composeEditorOpen = $state(false);
let composeEditorFilePath = $state("");
let composeEditorProjectName = $state("");
let fsDiffOpen = $state(false);
let selectedContainerForFsDiff = $state<ContainerType | null>(null);
let restartPolicyOpen = $state(false);
let selectedContainerForRestartPolicy = $state<ContainerType | null>(null);
let recordingsBrowserOpen = $state(false);

let selectedContainerIds = $state<Set<string>>(new Set());
let selectAll = $state(false);

const containers = $derived(containersStore.containers);
const isLoadingContainers = $derived(containersStore.isLoadingContainers);
const containerError = $derived(containersStore.containerError);
const containerOperationInProgress = $derived(
	containersStore.containerOperationInProgress,
);
const connectionStatus = $derived(dockerStore.connectionStatus);

// push local filter state into the store so it can do the actual filtering
$effect(() => {
	containersStore.setContainerSearchTerm(searchTerm);
});

$effect(() => {
	containersStore.setContainerFilter(statusFilter);
});

$effect(() => {
	containersStore.setContainerSortBy(sortBy);
});

const filteredContainers = $derived(() => {
	let filtered = containers;

	if (statusFilter !== "all") {
		filtered = filtered.filter((container) => {
			switch (statusFilter) {
				case "running":
					return container.state === "running";
				case "stopped":
					return container.state === "exited" || container.state === "created";
				case "paused":
					return container.state === "paused";
				default:
					return true;
			}
		});
	}

	if (searchTerm.trim()) {
		const term = searchTerm.toLowerCase();
		filtered = filtered.filter(
			(container) =>
				container.names.some((name) => name.toLowerCase().includes(term)) ||
				container.image.toLowerCase().includes(term) ||
				container.id.toLowerCase().includes(term),
		);
	}

	const sorted = [...filtered];
	sorted.sort((a, b) => {
		switch (sortBy) {
			case "name":
				return (a.names[0] || "").localeCompare(b.names[0] || "");
			case "status":
				return a.state.localeCompare(b.state);
			case "created":
				return b.created - a.created;
			case "image":
				return a.image.localeCompare(b.image);
			default:
				return 0;
		}
	});

	return sorted;
});

// group containers by their compose project label, rest go to standalone
const composeGroups = $derived(() => {
	const all = filteredContainers();
	const groups: Record<
		string,
		{ containers: ContainerType[]; running: number; stopped: number }
	> = {};
	const standalone: ContainerType[] = [];

	for (const container of all) {
		const project = container.labels?.["com.docker.compose.project"];
		if (project) {
			if (!groups[project]) {
				groups[project] = { containers: [], running: 0, stopped: 0 };
			}
			groups[project].containers.push(container);
			if (container.state === "running") {
				groups[project].running++;
			} else {
				groups[project].stopped++;
			}
		} else {
			standalone.push(container);
		}
	}

	return { groups, standalone };
});

function getStatusBadge(status: string) {
	switch (status) {
		case "running":
			return {
				variant: "default" as const,
				class: "bg-green-600 text-white hover:bg-green-700",
				icon: Play,
			};
		case "exited":
		case "stopped":
			return {
				variant: "secondary" as const,
				class: "bg-gray-500 text-white hover:bg-gray-600",
				icon: StopCircle,
			};
		case "paused":
			return {
				variant: "default" as const,
				class: "bg-yellow-600 text-white hover:bg-yellow-700",
				icon: Pause,
			};
		case "created":
			return {
				variant: "outline" as const,
				class: "border-blue-500 text-blue-600",
				icon: Clock,
			};
		case "restarting":
			return {
				variant: "default" as const,
				class: "bg-blue-600 text-white hover:bg-blue-700",
				icon: RotateCcw,
			};
		default:
			return {
				variant: "secondary" as const,
				class: "",
				icon: AlertCircle,
			};
	}
}

// docker crams health into the status string, dig it out
function getHealthStatus(
	container: ContainerType,
): { status: string; color: string } | null {
	const statusStr = container.status?.toLowerCase() || "";
	if (statusStr.includes("(healthy)")) {
		return { status: "healthy", color: "text-green-600" };
	}
	if (statusStr.includes("(unhealthy)")) {
		return { status: "unhealthy", color: "text-red-600" };
	}
	if (statusStr.includes("(health: starting)")) {
		return { status: "starting", color: "text-yellow-600" };
	}
	return null;
}

function getContainerDisplayName(container: ContainerType) {
	return (
		container.names[0]?.replace(/^\//, "") || container.id.substring(0, 12)
	);
}

function getContainerPorts(container: ContainerType) {
	if (!container.ports || container.ports.length === 0) {
		return "-";
	}

	const uniquePorts = new Set<string>();
	for (const port of container.ports) {
		if (port.public_port) {
			uniquePorts.add(`${port.public_port}:${port.private_port}`);
		} else {
			uniquePorts.add(`${port.private_port}/${port.type}`);
		}
	}

	return Array.from(uniquePorts).join(", ");
}

function formatTimeSince(timestamp: number) {
	const now = Date.now() / 1000;
	const diff = now - timestamp;

	if (diff < 60) return "Just now";
	if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
	if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
	return `${Math.floor(diff / 86400)}d ago`;
}

async function handleContainerAction(
	action:
		| "start"
		| "stop"
		| "restart"
		| "remove"
		| "kill"
		| "pause"
		| "unpause",
	container: ContainerType,
) {
	try {
		const success = await containersStore.performContainerAction(
			action,
			container.id,
		);

		if (success) {
			toast.success(
				`Successfully ${action === "remove" ? "removed" : `${action}ed`} container ${getContainerDisplayName(container)}`,
			);
		} else {
			throw new Error(containerError || `Failed to ${action} container`);
		}
	} catch (error: any) {
		console.error(`Failed to ${action} container:`, error);
		toast.error(`Failed to ${action} container: ${error.message}`);
	}
}

async function handleRefresh() {
	try {
		await containersStore.loadContainers(true);
		toast.success("Containers refreshed successfully");
	} catch (error) {
		console.error("Failed to refresh containers:", error);
		toast.error("Failed to refresh containers");
	}
}

function handleExport() {
	try {
		const exportData = filteredContainers().map((c) => ({
			id: c.id.substring(0, 12),
			name: getContainerDisplayName(c),
			image: c.image,
			state: c.state,
			status: c.status,
			ports: getContainerPorts(c),
			created: new Date(c.created * 1000).toISOString(),
		}));

		const json = JSON.stringify(exportData, null, 2);
		const blob = new Blob([json], { type: "application/json" });
		const url = URL.createObjectURL(blob);
		const a = document.createElement("a");
		a.href = url;
		a.download = `docsee-containers-${new Date().toISOString().split("T")[0]}.json`;
		document.body.appendChild(a);
		a.click();
		document.body.removeChild(a);
		URL.revokeObjectURL(url);
		toast.success(`Exported ${exportData.length} containers`);
	} catch {
		toast.error("Failed to export containers");
	}
}

function handleCreateContainer() {
	createContainerOpen = true;
}

async function handleComposeAction(
	action: "up" | "down" | "restart",
	projectName: string,
) {
	try {
		composeOperationInProgress = projectName;
		if (action === "up") {
			await composeUp(projectName);
		} else if (action === "down") {
			await composeDown(projectName, false);
		} else {
			await composeRestart(projectName);
		}
		toast.success(`Compose ${action} completed for ${projectName}`);
		await containersStore.loadContainers(true);
	} catch (err: any) {
		console.error(`Compose ${action} failed:`, err);
		toast.error(`Compose ${action} failed: ${err.message || err}`);
	} finally {
		composeOperationInProgress = null;
	}
}

async function handleEditCompose(projectName: string) {
	try {
		const projects = await listComposeProjects();
		const project = projects.find((p) => p.name === projectName);
		if (project && project.config_files.length > 0) {
			composeEditorFilePath = project.config_files[0];
			composeEditorProjectName = projectName;
			composeEditorOpen = true;
		} else {
			toast.error("Could not find compose file for this project");
		}
	} catch (err: any) {
		toast.error(`Failed to find compose file: ${err.message || err}`);
	}
}

function toggleContainerSelection(id: string) {
	const newSet = new Set(selectedContainerIds);
	if (newSet.has(id)) {
		newSet.delete(id);
	} else {
		newSet.add(id);
	}
	selectedContainerIds = newSet;
	selectAll = newSet.size === filteredContainers().length;
}

function toggleSelectAll() {
	if (selectAll) {
		selectedContainerIds = new Set();
		selectAll = false;
	} else {
		selectedContainerIds = new Set(filteredContainers().map((c) => c.id));
		selectAll = true;
	}
}

async function handleBulkAction(
	action: "start" | "stop" | "restart" | "remove",
) {
	const ids = Array.from(selectedContainerIds);
	if (ids.length === 0) return;

	const confirmed =
		action === "remove"
			? confirm(`Are you sure you want to remove ${ids.length} container(s)?`)
			: true;
	if (!confirmed) return;

	let successCount = 0;
	for (const id of ids) {
		try {
			const success = await containersStore.performContainerAction(action, id);
			if (success) successCount++;
		} catch (error) {
			console.error(`Failed to ${action} container ${id}:`, error);
		}
	}

	toast.success(
		`${action} completed for ${successCount}/${ids.length} containers`,
	);
	selectedContainerIds = new Set();
	selectAll = false;
}

function handleViewLogs(container: ContainerType) {
	selectedContainerForLogs = container;
	logsViewerOpen = true;
}

function handleViewStats(container: ContainerType) {
	selectedContainerForStats = container;
	statsViewerOpen = true;
}

function handleInspect(container: ContainerType) {
	selectedContainerForInspect = container;
	inspectOpen = true;
}

function handleShellAccess(container: ContainerType) {
	selectedContainerForShell = container;
	shellAccessOpen = true;
}

function handleFileBrowser(container: ContainerType) {
	selectedContainerForFileBrowser = container;
	fileBrowserOpen = true;
}

function handleFsDiff(container: ContainerType) {
	selectedContainerForFsDiff = container;
	fsDiffOpen = true;
}

function handleRestartPolicy(container: ContainerType) {
	selectedContainerForRestartPolicy = container;
	restartPolicyOpen = true;
}

onMount(async () => {
	if (containers.length === 0 && !isLoadingContainers) {
		await containersStore.loadContainers(true);
	}

	containersStore.startAutoRefresh(5000);
});

// pause polling while a viewer is open so the list doesnt jump under it
$effect(() => {
	if (logsViewerOpen || statsViewerOpen || shellAccessOpen || fileBrowserOpen) {
		containersStore.stopAutoRefresh();
	} else {
		if (typeof window !== "undefined") {
			containersStore.startAutoRefresh(5000);
		}
	}
});

onDestroy(() => {
	containersStore.stopAutoRefresh();
});
</script>

<svelte:head>
  <title>Containers - DocSee</title>
</svelte:head>

<div class="space-y-6 page-enter">
  <div
    class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between"
  >
    <div class="space-y-1">
      <h1 class="text-3xl font-bold tracking-tight">{$_('containers.title')}</h1>
      <p class="text-muted-foreground">
        Manage and monitor your Docker containers
      </p>

      {#if !connectionStatus.connected}
        <div class="flex items-center gap-2 text-sm">
          <div class="h-2 w-2 rounded-full bg-red-500"></div>
          <span class="text-red-600">Disconnected from Docker</span>
        </div>
      {:else}
        <div class="flex items-center gap-2 text-sm">
          <div class="h-2 w-2 rounded-full bg-green-500"></div>
          <span class="text-green-600">Connected</span>
          <span class="text-muted-foreground">•</span>
          <span class="text-muted-foreground"
            >{filteredContainers().length} containers</span
          >
        </div>
      {/if}
    </div>

    <div class="flex items-center gap-3">
      <Button
        variant="outline"
        size="sm"
        onclick={handleRefresh}
        disabled={isLoadingContainers}
      >
        <RefreshCw
          class="mr-2 h-4 w-4 {isLoadingContainers ? 'animate-spin' : ''}"
        />
        Refresh
      </Button>
      <div class="flex items-center rounded-md border">
        <Button
          variant={viewMode === "list" ? "secondary" : "ghost"}
          size="sm"
          class="rounded-r-none border-0"
          onclick={() => viewMode = "list"}
        >
          <LayoutList class="mr-1 h-3 w-3" />
          List
        </Button>
        <Button
          variant={viewMode === "compose" ? "secondary" : "ghost"}
          size="sm"
          class="rounded-l-none border-0"
          onclick={() => viewMode = "compose"}
        >
          <Layers class="mr-1 h-3 w-3" />
          Compose
        </Button>
      </div>
      <Button variant="outline" size="sm" onclick={handleExport}>
        <Download class="mr-2 h-4 w-4" />
        Export
      </Button>
      <Button variant="outline" size="sm" onclick={() => (recordingsBrowserOpen = true)}>
        <Video class="mr-2 h-4 w-4" />
        Recordings
      </Button>
      <Button size="sm" onclick={handleCreateContainer}>
        <Plus class="mr-2 h-4 w-4" />
        {$_('containers.create')}
      </Button>
    </div>
  </div>

  {#if containerError}
    <Alert.Root variant="destructive">
      <AlertCircle class="h-4 w-4" />
      <Alert.Title>Error</Alert.Title>
      <Alert.Description>{containerError}</Alert.Description>
    </Alert.Root>
  {/if}

  <Card.Root>
    <Card.Content class="p-4">
      <div class="flex flex-col gap-4 sm:flex-row sm:items-center">
        <div class="relative flex-1">
          <Search
            class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground"
          />
          <Input
            placeholder={$_('containers.search_placeholder')}
            bind:value={searchTerm}
            class="pl-10"
          />
        </div>

        <Select.Root type="single" bind:value={statusFilter}>
          <Select.Trigger class="w-full sm:w-[180px]">
            <Filter class="mr-2 h-4 w-4" />
            <span class="truncate">
              {statusFilter === "all"
                ? "All Status"
                : statusFilter === "running"
                  ? "Running"
                  : statusFilter === "stopped"
                    ? "Stopped"
                    : statusFilter === "paused"
                      ? "Paused"
                      : "All Status"}
            </span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="all" label="All Status">All Status</Select.Item>
            <Select.Item value="running" label="Running">Running</Select.Item>
            <Select.Item value="stopped" label="Stopped">Stopped</Select.Item>
            <Select.Item value="paused" label="Paused">Paused</Select.Item>
          </Select.Content>
        </Select.Root>

        <Select.Root type="single" bind:value={sortBy}>
          <Select.Trigger class="w-full sm:w-[140px]">
            <span class="truncate">
              Sort by {sortBy === "name"
                ? "Name"
                : sortBy === "status"
                  ? "Status"
                  : sortBy === "created"
                    ? "Created"
                    : "Image"}
            </span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="name">Name</Select.Item>
            <Select.Item value="status">Status</Select.Item>
            <Select.Item value="created">Created</Select.Item>
            <Select.Item value="image">Image</Select.Item>
          </Select.Content>
        </Select.Root>
      </div>
    </Card.Content>
  </Card.Root>

  {#if selectedContainerIds.size > 0}
    <div class="flex items-center gap-3 p-3 bg-muted/50 border rounded-lg">
      <Badge variant="secondary" class="font-medium">
        {selectedContainerIds.size} selected
      </Badge>
      <Separator orientation="vertical" class="h-6" />
      <Button variant="outline" size="sm" class="btn-press" onclick={() => handleBulkAction("start")}>
        <Play class="mr-1 h-3 w-3" /> Start All
      </Button>
      <Button variant="outline" size="sm" class="btn-press" onclick={() => handleBulkAction("stop")}>
        <Square class="mr-1 h-3 w-3" /> Stop All
      </Button>
      <Button variant="outline" size="sm" class="btn-press" onclick={() => handleBulkAction("restart")}>
        <RotateCcw class="mr-1 h-3 w-3" /> Restart All
      </Button>
      <Button variant="destructive" size="sm" class="btn-press" onclick={() => handleBulkAction("remove")}>
        <Trash2 class="mr-1 h-3 w-3" /> Remove All
      </Button>
      <div class="ml-auto">
        <Button variant="ghost" size="sm" onclick={() => { selectedContainerIds = new Set(); selectAll = false; }}>
          Clear Selection
        </Button>
      </div>
    </div>
  {/if}

  {#if viewMode === "compose"}
    {@const groups = composeGroups()}
    {#if Object.keys(groups.groups).length === 0 && groups.standalone.length === 0}
      <Card.Root>
        <Card.Content class="py-12">
          <div class="flex flex-col items-center justify-center text-center">
            <Layers class="mb-4 h-12 w-12 text-muted-foreground/50" />
            <h3 class="mb-2 text-lg font-semibold">No compose projects found</h3>
            <p class="text-sm text-muted-foreground max-w-md">
              No containers with Docker Compose labels were found. Start a compose project to see grouping here.
            </p>
          </div>
        </Card.Content>
      </Card.Root>
    {:else}
      <div class="space-y-4">
        {#each Object.entries(groups.groups).sort(([a], [b]) => a.localeCompare(b)) as [projectName, group]}
          <Card.Root>
            <Card.Header class="pb-3">
              <div class="flex items-center justify-between">
                <Card.Title class="flex items-center gap-2 text-base">
                  <FolderOpen class="h-4 w-4 text-blue-600" />
                  {projectName}
                  <Badge variant="outline" class="ml-2 text-xs">
                    {group.containers.length} service{group.containers.length !== 1 ? 's' : ''}
                  </Badge>
                </Card.Title>
                <div class="flex items-center gap-2">
                  {#if group.running > 0}
                    <Badge variant="default" class="bg-green-600 text-white text-xs">
                      {group.running} running
                    </Badge>
                  {/if}
                  {#if group.stopped > 0}
                    <Badge variant="secondary" class="text-xs">
                      {group.stopped} stopped
                    </Badge>
                  {/if}
                  <Separator orientation="vertical" class="h-6 mx-1" />
                  <div class="flex items-center gap-1">
                    <Button
                      variant="outline"
                      size="icon"
                      class="h-7 w-7"
                      onclick={() => handleEditCompose(projectName)}
                      title="Edit Compose File"
                    >
                      <Pencil class="h-3 w-3" />
                    </Button>
                    <Button
                      variant="outline"
                      size="icon"
                      class="h-7 w-7"
                      onclick={() => handleComposeAction("up", projectName)}
                      disabled={composeOperationInProgress === projectName}
                      title="Compose Up"
                    >
                      <Play class="h-3 w-3" />
                    </Button>
                    <Button
                      variant="outline"
                      size="icon"
                      class="h-7 w-7"
                      onclick={() => handleComposeAction("down", projectName)}
                      disabled={composeOperationInProgress === projectName}
                      title="Compose Down"
                    >
                      <Square class="h-3 w-3" />
                    </Button>
                    <Button
                      variant="outline"
                      size="icon"
                      class="h-7 w-7"
                      onclick={() => handleComposeAction("restart", projectName)}
                      disabled={composeOperationInProgress === projectName}
                      title="Compose Restart"
                    >
                      <RotateCcw class="h-3 w-3" />
                    </Button>
                  </div>
                </div>
              </div>
            </Card.Header>
            <Card.Content class="p-0">
              <Table.Root>
                <Table.Header>
                  <Table.Row>
                    <Table.Head class="min-w-[120px]">Service</Table.Head>
                    <Table.Head class="min-w-[160px]">Container</Table.Head>
                    <Table.Head class="min-w-[100px]">Status</Table.Head>
                    <Table.Head class="min-w-[140px]">Image</Table.Head>
                    <Table.Head class="min-w-[120px]">Ports</Table.Head>
                    <Table.Head class="w-[80px] text-right">Actions</Table.Head>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {#each group.containers as container (container.id)}
                    {@const statusBadge = getStatusBadge(container.state)}
                    {@const StatusIcon = statusBadge.icon}
                    {@const serviceName = container.labels?.["com.docker.compose.service"] || "unknown"}
                    <Table.Row class="hover:bg-muted/50">
                      <Table.Cell>
                        <Badge variant="outline" class="font-mono text-xs">{serviceName}</Badge>
                      </Table.Cell>
                      <Table.Cell class="font-medium">
                        <div class="font-medium truncate text-sm">{getContainerDisplayName(container)}</div>
                        <div class="text-xs text-muted-foreground font-mono">{container.id.substring(0, 12)}</div>
                      </Table.Cell>
                      <Table.Cell>
                        <Badge variant={statusBadge.variant} class="{statusBadge.class} gap-1 text-xs">
                          <StatusIcon class="h-3 w-3" />
                          {container.state}
                        </Badge>
                      </Table.Cell>
                      <Table.Cell>
                        <div class="font-mono text-xs truncate">{container.image}</div>
                      </Table.Cell>
                      <Table.Cell>
                        <div class="font-mono text-xs truncate">{getContainerPorts(container)}</div>
                      </Table.Cell>
                      <Table.Cell class="text-right">
                        <DropdownMenu.Root>
                          <DropdownMenu.Trigger>
                            <Button variant="ghost" size="icon" class="h-7 w-7">
                              <MoreHorizontal class="h-4 w-4" />
                            </Button>
                          </DropdownMenu.Trigger>
                          <DropdownMenu.Content align="end" class="w-[140px]">
                            {#if container.state === "running"}
                              <DropdownMenu.Item onclick={() => handleContainerAction("stop", container)}>
                                <Square class="mr-2 h-4 w-4" /> Stop
                              </DropdownMenu.Item>
                              <DropdownMenu.Item onclick={() => handleContainerAction("restart", container)}>
                                <RotateCcw class="mr-2 h-4 w-4" /> Restart
                              </DropdownMenu.Item>
                            {:else if container.state === "exited" || container.state === "created"}
                              <DropdownMenu.Item onclick={() => handleContainerAction("start", container)}>
                                <Play class="mr-2 h-4 w-4" /> Start
                              </DropdownMenu.Item>
                            {:else if container.state === "paused"}
                              <DropdownMenu.Item onclick={() => handleContainerAction("unpause", container)}>
                                <Play class="mr-2 h-4 w-4" /> Unpause
                              </DropdownMenu.Item>
                            {/if}
                            <DropdownMenu.Separator />
                            <DropdownMenu.Item onclick={() => handleViewLogs(container)}>
                              <FileText class="mr-2 h-4 w-4" /> Logs
                            </DropdownMenu.Item>
                            <DropdownMenu.Item onclick={() => handleInspect(container)}>
                              <Settings class="mr-2 h-4 w-4" /> Inspect
                            </DropdownMenu.Item>
                          </DropdownMenu.Content>
                        </DropdownMenu.Root>
                      </Table.Cell>
                    </Table.Row>
                  {/each}
                </Table.Body>
              </Table.Root>
            </Card.Content>
          </Card.Root>
        {/each}

        {#if groups.standalone.length > 0}
          <Card.Root>
            <Card.Header class="pb-3">
              <Card.Title class="flex items-center gap-2 text-base">
                <Container class="h-4 w-4 text-muted-foreground" />
                Standalone Containers
                <Badge variant="outline" class="ml-2 text-xs">
                  {groups.standalone.length}
                </Badge>
              </Card.Title>
            </Card.Header>
            <Card.Content class="p-0">
              <Table.Root>
                <Table.Header>
                  <Table.Row>
                    <Table.Head class="min-w-[200px]">Container</Table.Head>
                    <Table.Head class="min-w-[100px]">Status</Table.Head>
                    <Table.Head class="min-w-[140px]">Image</Table.Head>
                    <Table.Head class="min-w-[120px]">Ports</Table.Head>
                    <Table.Head class="w-[80px] text-right">Actions</Table.Head>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {#each groups.standalone as container (container.id)}
                    {@const statusBadge = getStatusBadge(container.state)}
                    {@const StatusIcon = statusBadge.icon}
                    <Table.Row class="hover:bg-muted/50">
                      <Table.Cell class="font-medium">
                        <div class="font-medium truncate text-sm">{getContainerDisplayName(container)}</div>
                        <div class="text-xs text-muted-foreground font-mono">{container.id.substring(0, 12)}</div>
                      </Table.Cell>
                      <Table.Cell>
                        <Badge variant={statusBadge.variant} class="{statusBadge.class} gap-1 text-xs">
                          <StatusIcon class="h-3 w-3" />
                          {container.state}
                        </Badge>
                      </Table.Cell>
                      <Table.Cell>
                        <div class="font-mono text-xs truncate">{container.image}</div>
                      </Table.Cell>
                      <Table.Cell>
                        <div class="font-mono text-xs truncate">{getContainerPorts(container)}</div>
                      </Table.Cell>
                      <Table.Cell class="text-right">
                        <DropdownMenu.Root>
                          <DropdownMenu.Trigger>
                            <Button variant="ghost" size="icon" class="h-7 w-7">
                              <MoreHorizontal class="h-4 w-4" />
                            </Button>
                          </DropdownMenu.Trigger>
                          <DropdownMenu.Content align="end" class="w-[140px]">
                            {#if container.state === "running"}
                              <DropdownMenu.Item onclick={() => handleContainerAction("stop", container)}>
                                <Square class="mr-2 h-4 w-4" /> Stop
                              </DropdownMenu.Item>
                            {:else if container.state === "exited" || container.state === "created"}
                              <DropdownMenu.Item onclick={() => handleContainerAction("start", container)}>
                                <Play class="mr-2 h-4 w-4" /> Start
                              </DropdownMenu.Item>
                            {:else if container.state === "paused"}
                              <DropdownMenu.Item onclick={() => handleContainerAction("unpause", container)}>
                                <Play class="mr-2 h-4 w-4" /> Unpause
                              </DropdownMenu.Item>
                            {/if}
                            <DropdownMenu.Separator />
                            <DropdownMenu.Item onclick={() => handleViewLogs(container)}>
                              <FileText class="mr-2 h-4 w-4" /> Logs
                            </DropdownMenu.Item>
                          </DropdownMenu.Content>
                        </DropdownMenu.Root>
                      </Table.Cell>
                    </Table.Row>
                  {/each}
                </Table.Body>
              </Table.Root>
            </Card.Content>
          </Card.Root>
        {/if}
      </div>
    {/if}
  {/if}

  {#if viewMode === "list"}
  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-2">
        <Container class="h-5 w-5" />
        Container List
      </Card.Title>
      <Card.Description>
        {#if isLoadingContainers}
          Loading containers...
        {:else}
          {filteredContainers().length} of {containers.length} containers
          {#if statusFilter !== "all"}
            • Filtered by {statusFilter}
          {/if}
          {#if searchTerm.trim()}
            • Search: "{searchTerm}"
          {/if}
        {/if}
      </Card.Description>
    </Card.Header>

    <Card.Content class="p-0">
      {#if isLoadingContainers}
        <div class="p-6 space-y-4">
          {#each Array(4) as _}
            <div class="flex items-center space-x-4">
              <Skeleton class="h-10 w-10 rounded-lg" />
              <div class="flex-1 space-y-2">
                <Skeleton class="h-4 w-[200px]" />
                <Skeleton class="h-3 w-[300px]" />
              </div>
              <Skeleton class="h-6 w-16 rounded-full" />
              <Skeleton class="h-8 w-8 rounded" />
            </div>
          {/each}
        </div>
      {:else if filteredContainers().length === 0}
        <div
          class="flex flex-col items-center justify-center py-12 text-center"
        >
          <Container class="mb-4 h-12 w-12 text-muted-foreground/50" />
          <h3 class="mb-2 text-lg font-semibold">No containers found</h3>
          <p class="mb-4 text-sm text-muted-foreground max-w-md">
            {searchTerm || statusFilter !== "all"
              ? "No containers match your current filters. Try adjusting your search or filter criteria."
              : connectionStatus.connected
                ? "No containers are currently available. Create your first container to get started."
                : "Connect to Docker to see your containers."}
          </p>
          {#if searchTerm || statusFilter !== "all"}
            <Button
              variant="outline"
              size="sm"
              onclick={() => {
                searchTerm = "";
                statusFilter = "all";
              }}
            >
              Clear Filters
            </Button>
          {:else if connectionStatus.connected}
            <Button size="sm" onclick={handleCreateContainer}>
              <Plus class="mr-2 h-4 w-4" />
              Create Your First Container
            </Button>
          {/if}
        </div>
      {:else}
        <div class="overflow-x-auto">
          <Table.Root>
            <Table.Header>
              <Table.Row>
                <Table.Head class="w-[40px]">
                  <input type="checkbox" checked={selectAll} onchange={toggleSelectAll} class="rounded border-muted-foreground/50" />
                </Table.Head>
                <Table.Head class="min-w-[200px]">Container</Table.Head>
                <Table.Head class="min-w-[120px]">Status</Table.Head>
                <Table.Head class="min-w-[180px]">Image</Table.Head>
                <Table.Head class="min-w-[140px]">Ports</Table.Head>
                <Table.Head class="min-w-[100px]">Created</Table.Head>
                <Table.Head class="w-[100px] text-right">Actions</Table.Head>
              </Table.Row>
            </Table.Header>
            <Table.Body>
              {#each filteredContainers() as container (container.id)}
                {@const statusBadge = getStatusBadge(container.state)}
                {@const StatusIcon = statusBadge.icon}
                {@const displayName = getContainerDisplayName(container)}
                {@const isOperationInProgress =
                  containerOperationInProgress?.includes(container.id)}

                <Table.Row class="group hover:bg-muted/50">
                  <Table.Cell>
                    <input
                      type="checkbox"
                      checked={selectedContainerIds.has(container.id)}
                      onchange={() => toggleContainerSelection(container.id)}
                      class="rounded border-muted-foreground/50"
                    />
                  </Table.Cell>
                  <Table.Cell class="font-medium">
                    <div class="flex items-center gap-3">
                      <div
                        class="flex h-8 w-8 items-center justify-center rounded-lg bg-muted transition-colors group-hover:bg-background"
                      >
                        <Container class="h-4 w-4" />
                      </div>
                      <div class="min-w-0 flex-1">
                        <div class="font-medium truncate" title={displayName}>
                          {displayName}
                        </div>
                        <div
                          class="text-xs text-muted-foreground font-mono truncate"
                          title={container.id}
                        >
                          {container.id.substring(0, 12)}
                        </div>
                      </div>
                    </div>
                  </Table.Cell>

                  <Table.Cell>
                    <Badge
                      variant={statusBadge.variant}
                      class="{statusBadge.class} gap-1.5 font-medium"
                    >
                      <StatusIcon class="h-3 w-3" />
                      {container.state}
                    </Badge>
                    {@const health = getHealthStatus(container)}
                    {#if health}
                      <Badge variant="outline" class="gap-1 text-xs {health.color} ml-1">
                        <HeartPulse class="h-3 w-3" />
                        {health.status}
                      </Badge>
                    {/if}
                  </Table.Cell>

                  <Table.Cell>
                    <div
                      class="font-mono text-sm truncate"
                      title={container.image}
                    >
                      {container.image}
                    </div>
                    {#if container.image_id}
                      <div
                        class="text-xs text-muted-foreground font-mono truncate"
                        title={container.image_id}
                      >
                        {container.image_id.substring(7, 19)}
                      </div>
                    {/if}
                  </Table.Cell>

                  <Table.Cell>
                    <div
                      class="font-mono text-sm truncate"
                      title={getContainerPorts(container)}
                    >
                      {getContainerPorts(container)}
                    </div>
                  </Table.Cell>

                  <Table.Cell class="text-muted-foreground">
                    <span
                      class="text-sm"
                      title={new Date(
                        container.created * 1000,
                      ).toLocaleString()}
                    >
                      {formatTimeSince(container.created)}
                    </span>
                  </Table.Cell>

                  <Table.Cell class="text-right">
                    <DropdownMenu.Root>
                      <DropdownMenu.Trigger>
                        <Button
                          variant="ghost"
                          size="icon"
                          class="h-8 w-8"
                          disabled={isOperationInProgress}
                        >
                          {#if isOperationInProgress}
                            <RefreshCw class="h-4 w-4 animate-spin" />
                          {:else}
                            <MoreHorizontal class="h-4 w-4" />
                          {/if}
                          <span class="sr-only">Open menu</span>
                        </Button>
                      </DropdownMenu.Trigger>
                      <DropdownMenu.Content align="end" class="w-[160px]">
                        {#if container.state === "running"}
                          <DropdownMenu.Item
                            onclick={() =>
                              handleContainerAction("stop", container)}
                          >
                            <Square class="mr-2 h-4 w-4" />
                            Stop
                          </DropdownMenu.Item>
                          <DropdownMenu.Item
                            onclick={() =>
                              handleContainerAction("restart", container)}
                          >
                            <RotateCcw class="mr-2 h-4 w-4" />
                            Restart
                          </DropdownMenu.Item>
                          <DropdownMenu.Item
                            onclick={() =>
                              handleContainerAction("pause", container)}
                          >
                            <Pause class="mr-2 h-4 w-4" />
                            Pause
                          </DropdownMenu.Item>
                        {:else if container.state === "exited" || container.state === "created"}
                          <DropdownMenu.Item
                            onclick={() =>
                              handleContainerAction("start", container)}
                          >
                            <Play class="mr-2 h-4 w-4" />
                            Start
                          </DropdownMenu.Item>
                        {:else if container.state === "paused"}
                          <DropdownMenu.Item
                            onclick={() =>
                              handleContainerAction("unpause", container)}
                          >
                            <Play class="mr-2 h-4 w-4" />
                            Unpause
                          </DropdownMenu.Item>
                        {/if}

                        <DropdownMenu.Separator />

                        <DropdownMenu.Item
                          onclick={() => handleShellAccess(container)}
                        >
                          <Terminal class="mr-2 h-4 w-4" />
                          Shell
                        </DropdownMenu.Item>
                        <DropdownMenu.Item
                          onclick={() => handleFileBrowser(container)}
                        >
                          <FolderSearch class="mr-2 h-4 w-4" />
                          Browse Files
                        </DropdownMenu.Item>
                        <DropdownMenu.Item
                          onclick={() => handleViewLogs(container)}
                        >
                          <FileText class="mr-2 h-4 w-4" />
                          Logs
                        </DropdownMenu.Item>
                        <DropdownMenu.Item
                          onclick={() => handleViewStats(container)}
                        >
                          <Activity class="mr-2 h-4 w-4" />
                          Stats
                        </DropdownMenu.Item>
                        <DropdownMenu.Item
                          onclick={() => handleInspect(container)}
                        >
                          <Settings class="mr-2 h-4 w-4" />
                          Inspect
                        </DropdownMenu.Item>
                        <DropdownMenu.Item
                          onclick={() => handleFsDiff(container)}
                        >
                          <FolderOpen class="mr-2 h-4 w-4" />
                          FS Changes
                        </DropdownMenu.Item>
                        <DropdownMenu.Item
                          onclick={() => handleRestartPolicy(container)}
                        >
                          <RotateCcw class="mr-2 h-4 w-4" />
                          Restart Policy
                        </DropdownMenu.Item>

                        <DropdownMenu.Separator />

                        <DropdownMenu.Item
                          class="text-destructive focus:text-destructive"
                          onclick={() =>
                            handleContainerAction("remove", container)}
                        >
                          <Trash2 class="mr-2 h-4 w-4" />
                          Remove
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
    </Card.Content>
  </Card.Root>
  {/if}
</div>

{#if selectedContainerForLogs}
  <LogsViewer
    containerId={selectedContainerForLogs.id}
    containerName={getContainerDisplayName(selectedContainerForLogs)}
    open={logsViewerOpen}
    onOpenChange={(open) => {
      logsViewerOpen = open;
      if (!open) {
        selectedContainerForLogs = null;
      }
    }}
  />
{/if}

{#if selectedContainerForStats}
  <StatsViewer
    containerId={selectedContainerForStats.id}
    containerName={getContainerDisplayName(selectedContainerForStats)}
    open={statsViewerOpen}
    onOpenChange={(open) => {
      statsViewerOpen = open;
      if (!open) {
        selectedContainerForStats = null;
      }
    }}
  />
{/if}

<CreateContainerDialog
  open={createContainerOpen}
  onOpenChange={(open) => {
    createContainerOpen = open;
  }}
/>

{#if selectedContainerForInspect}
  <ContainerInspect
    containerId={selectedContainerForInspect.id}
    containerName={getContainerDisplayName(selectedContainerForInspect)}
    open={inspectOpen}
    onOpenChange={(open) => {
      inspectOpen = open;
      if (!open) {
        selectedContainerForInspect = null;
      }
    }}
  />
{/if}

{#if selectedContainerForFileBrowser}
  <FileBrowser
    containerId={selectedContainerForFileBrowser.id}
    containerName={getContainerDisplayName(selectedContainerForFileBrowser)}
    open={fileBrowserOpen}
    onOpenChange={(open) => {
      fileBrowserOpen = open;
      if (!open) {
        selectedContainerForFileBrowser = null;
      }
    }}
  />
{/if}

{#if composeEditorFilePath}
  <ComposeEditor
    filePath={composeEditorFilePath}
    projectName={composeEditorProjectName}
    open={composeEditorOpen}
    onOpenChange={(open) => {
      composeEditorOpen = open;
      if (!open) {
        composeEditorFilePath = "";
        composeEditorProjectName = "";
      }
    }}
  />
{/if}

{#if selectedContainerForShell}
  <ShellAccess
    containerId={selectedContainerForShell.id}
    containerName={getContainerDisplayName(selectedContainerForShell)}
    open={shellAccessOpen}
    onOpenChange={(open) => {
      shellAccessOpen = open;
      if (!open) {
        selectedContainerForShell = null;
      }
    }}
  />
{/if}

{#if selectedContainerForFsDiff}
  <ContainerFsChanges
    containerId={selectedContainerForFsDiff.id}
    containerName={getContainerDisplayName(selectedContainerForFsDiff)}
    open={fsDiffOpen}
    onOpenChange={(open) => {
      fsDiffOpen = open;
      if (!open) selectedContainerForFsDiff = null;
    }}
  />
{/if}

{#if selectedContainerForRestartPolicy}
  <RestartPolicyEditor
    containerId={selectedContainerForRestartPolicy.id}
    containerName={getContainerDisplayName(selectedContainerForRestartPolicy)}
    open={restartPolicyOpen}
    onOpenChange={(open) => {
      restartPolicyOpen = open;
      if (!open) selectedContainerForRestartPolicy = null;
    }}
  />
{/if}

<RecordingsBrowser open={recordingsBrowserOpen} onOpenChange={(o) => (recordingsBrowserOpen = o)} />
