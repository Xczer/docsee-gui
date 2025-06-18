<script lang="ts">
import {
	AlertCircle,
	Archive,
	CheckCircle2,
	Clock,
	Database,
	Download,
	Filter,
	FolderOpen,
	HardDrive,
	MoreHorizontal,
	RefreshCw,
	Search,
	Server,
	Settings,
	Trash2,
	Upload,
} from "lucide-svelte";
import { onDestroy, onMount } from "svelte";

import * as Alert from "$lib/components/ui/alert";
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import * as Card from "$lib/components/ui/card";
import * as Dialog from "$lib/components/ui/dialog";
import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
import { Input } from "$lib/components/ui/input";
import { Label } from "$lib/components/ui/label";
import * as Select from "$lib/components/ui/select";
import { Separator } from "$lib/components/ui/separator";
import { Skeleton } from "$lib/components/ui/skeleton";
import * as Table from "$lib/components/ui/table";

import { CreateVolumeDialog } from "$lib/components/containers";
import { exportVolume, importVolume } from "$lib/services/tauri-commands";
import { dockerStore } from "$lib/stores/docker.svelte";
import { volumesStore } from "$lib/stores/volumes.svelte";
import type { Volume } from "$lib/types/volume";
import { toast } from "svelte-sonner";

let createVolumeOpen = $state(false);
let exportDialogOpen = $state(false);
let importDialogOpen = $state(false);
let selectedVolumeForBackup = $state<Volume | null>(null);
let exportPath = $state("");
let importPath = $state("");
let isExporting = $state(false);
let isImporting = $state(false);

let searchTerm = $state("");
let usageFilter = $state<string>("all");
let sortBy = $state("name");

const volumes = $derived(volumesStore.volumes);
const isLoadingVolumes = $derived(volumesStore.isLoadingVolumes);
const volumeError = $derived(volumesStore.volumeError);
const volumeOperationInProgress = $derived(
	volumesStore.volumeOperationInProgress,
);
const connectionStatus = $derived(dockerStore.connectionStatus);

$effect(() => {
	volumesStore.setVolumeSearchTerm(searchTerm);
});

$effect(() => {
	volumesStore.setVolumeFilter(usageFilter);
});

$effect(() => {
	volumesStore.setVolumeSortBy(sortBy);
});

const filteredVolumes = $derived(() => {
	let filtered = volumes;

	if (usageFilter !== "all") {
		filtered = filtered.filter((volume) => {
			switch (usageFilter) {
				case "used":
					return volumesStore.isVolumeInUse(volume);
				case "unused":
					return !volumesStore.isVolumeInUse(volume);
				case "local":
					return volume.driver === "local";
				case "external":
					return volume.driver !== "local";
				default:
					return true;
			}
		});
	}

	if (searchTerm.trim()) {
		const term = searchTerm.toLowerCase();
		filtered = filtered.filter((volume) => {
			return (
				volume.name.toLowerCase().includes(term) ||
				volume.driver.toLowerCase().includes(term) ||
				volume.mountpoint.toLowerCase().includes(term)
			);
		});
	}

	const sorted = [...filtered];
	sorted.sort((a, b) => {
		switch (sortBy) {
			case "name":
				return a.name.localeCompare(b.name);
			case "driver":
				return a.driver.localeCompare(b.driver);
			case "created":
				return (
					new Date(b.created_at).getTime() - new Date(a.created_at).getTime()
				);
			case "size": {
				const aSize = a.usage_data?.size || 0;
				const bSize = b.usage_data?.size || 0;
				return bSize - aSize;
			}
			case "usage": {
				const aUsage = a.usage_data?.ref_count || 0;
				const bUsage = b.usage_data?.ref_count || 0;
				return bUsage - aUsage;
			}
			default:
				return 0;
		}
	});

	return sorted;
});

const dashboardStats = $derived(() => {
	const totalVolumes = volumes.length;
	const usedVolumes = volumes.filter((vol) =>
		volumesStore.isVolumeInUse(vol),
	).length;
	const unusedVolumes = totalVolumes - usedVolumes;
	const totalSize = volumes.reduce(
		(sum, vol) => sum + (vol.usage_data?.size || 0),
		0,
	);
	const localVolumes = volumes.filter((vol) => vol.driver === "local").length;
	const externalVolumes = totalVolumes - localVolumes;

	return {
		totalVolumes,
		usedVolumes,
		unusedVolumes,
		totalSize,
		localVolumes,
		externalVolumes,
	};
});

function getStatusBadge(volume: Volume) {
	const inUse = volumesStore.isVolumeInUse(volume);
	const isLocal = volume.driver === "local";

	if (inUse) {
		return {
			variant: "default" as const,
			class: "bg-green-600 text-white hover:bg-green-700",
			icon: CheckCircle2,
			text: "In Use",
		};
	}
	if (isLocal) {
		return {
			variant: "secondary" as const,
			class: "bg-gray-500 text-white hover:bg-gray-600",
			icon: Archive,
			text: "Available",
		};
	}
	return {
		variant: "outline" as const,
		class: "border-blue-500 text-blue-600",
		icon: Server,
		text: "External",
	};
}

function getDriverBadge(driver: string) {
	switch (driver) {
		case "local":
			return {
				variant: "outline" as const,
				class: "border-green-500 text-green-600",
				icon: HardDrive,
			};
		case "nfs":
			return {
				variant: "outline" as const,
				class: "border-blue-500 text-blue-600",
				icon: Server,
			};
		default:
			return {
				variant: "outline" as const,
				class: "border-purple-500 text-purple-600",
				icon: Database,
			};
	}
}

async function handleVolumeAction(
	action: "remove" | "prune",
	volume?: Volume,
	options?: { force?: boolean },
) {
	try {
		let success = false;
		let actionName = "";

		switch (action) {
			case "remove":
				if (!volume) throw new Error("Volume is required for remove action");
				success = await volumesStore.removeVolume(volume.name, options?.force);
				actionName = "removed";
				break;
			case "prune":
				success = await volumesStore.pruneVolumes();
				actionName = "pruned";
				break;
		}

		if (success) {
			toast.success(
				`Successfully ${actionName} ${action === "remove" && volume ? `volume ${volume.name}` : "unused volumes"}`,
			);
		} else {
			throw new Error(volumeError || `Failed to ${action} volume`);
		}
	} catch (error: any) {
		console.error(`Failed to ${action} volume:`, error);
		toast.error(`Failed to ${action} volume: ${error.message}`);
	}
}

async function handleRefresh() {
	try {
		await volumesStore.loadVolumes();
		toast.success("Volumes refreshed successfully");
	} catch (error) {
		console.error("Failed to refresh volumes:", error);
		toast.error("Failed to refresh volumes");
	}
}

// no inspect dialog yet, just dump json to clipboard
async function handleInspectVolume(volume: Volume) {
	try {
		const json = JSON.stringify(volume, null, 2);
		await navigator.clipboard.writeText(json);
		toast.success(`Volume "${volume.name}" details copied to clipboard`);
	} catch {
		toast.error("Failed to copy volume details");
	}
}

function handleExportVolume(volume: Volume) {
	selectedVolumeForBackup = volume;
	exportPath = `~/Desktop/${volume.name}.tar.gz`;
	exportDialogOpen = true;
}

function handleImportVolume(volume: Volume) {
	selectedVolumeForBackup = volume;
	importPath = "";
	importDialogOpen = true;
}

async function handleExportConfirm() {
	if (!selectedVolumeForBackup || !exportPath.trim()) return;
	isExporting = true;
	try {
		const result = await exportVolume(
			selectedVolumeForBackup.name,
			exportPath.trim(),
		);
		toast.success(result);
		exportDialogOpen = false;
	} catch (error: any) {
		console.error("Failed to export volume:", error);
		toast.error(`Failed to export volume: ${error.message || error}`);
	} finally {
		isExporting = false;
	}
}

async function handleImportConfirm() {
	if (!selectedVolumeForBackup || !importPath.trim()) return;
	isImporting = true;
	try {
		const result = await importVolume(
			selectedVolumeForBackup.name,
			importPath.trim(),
		);
		toast.success(result);
		importDialogOpen = false;
	} catch (error: any) {
		console.error("Failed to import volume:", error);
		toast.error(`Failed to import volume: ${error.message || error}`);
	} finally {
		isImporting = false;
	}
}

onMount(async () => {
	if (volumes.length === 0 && !isLoadingVolumes) {
		await volumesStore.loadVolumes();
	}

	volumesStore.startAutoRefresh(10000);
});

onDestroy(() => {
	volumesStore.stopAutoRefresh();
});
</script>

<svelte:head>
  <title>Volumes - DocSee</title>
</svelte:head>

<div class="space-y-6">
  <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
    <div class="space-y-1">
      <h1 class="text-3xl font-bold tracking-tight">Volumes</h1>
      <p class="text-muted-foreground">
        Manage and monitor your Docker volumes and persistent storage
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
          <span class="text-muted-foreground">{filteredVolumes().length} volumes</span>
        </div>
      {/if}
    </div>

    <div class="flex items-center gap-3">
      <Button variant="outline" size="sm" onclick={handleRefresh} disabled={isLoadingVolumes}>
        <RefreshCw class="mr-2 h-4 w-4 {isLoadingVolumes ? 'animate-spin' : ''}" />
        Refresh
      </Button>
      <Button variant="outline" size="sm" onclick={() => handleVolumeAction("prune")}>
        <Trash2 class="mr-2 h-4 w-4" />
        Prune Unused
      </Button>
      <Button size="sm" onclick={() => createVolumeOpen = true}>
        <HardDrive class="mr-2 h-4 w-4" />
        Create Volume
      </Button>
    </div>
  </div>

  {#if volumeError}
    <Alert.Root variant="destructive">
      <AlertCircle class="h-4 w-4" />
      <Alert.Title>Error</Alert.Title>
      <Alert.Description>{volumeError}</Alert.Description>
    </Alert.Root>
  {/if}

  <div class="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
    <Card.Root>
      <Card.Content class="p-6">
        <div class="flex items-center justify-between">
          <div class="space-y-1">
            <p class="text-sm font-medium text-muted-foreground">
              Total Volumes
            </p>
            <p class="text-2xl font-bold">{dashboardStats().totalVolumes}</p>
          </div>
          <div
            class="flex h-10 w-10 items-center justify-center rounded-lg bg-primary/10 text-primary"
          >
            <HardDrive class="h-5 w-5" />
          </div>
        </div>
      </Card.Content>
    </Card.Root>

    <Card.Root>
      <Card.Content class="p-6">
        <div class="flex items-center justify-between">
          <div class="space-y-1">
            <p class="text-sm font-medium text-muted-foreground">In Use</p>
            <p class="text-2xl font-bold text-green-600">
              {dashboardStats().usedVolumes}
            </p>
          </div>
          <div
            class="flex h-10 w-10 items-center justify-center rounded-lg bg-green-600/10 text-green-600"
          >
            <CheckCircle2 class="h-5 w-5" />
          </div>
        </div>
      </Card.Content>
    </Card.Root>

    <Card.Root>
      <Card.Content class="p-6">
        <div class="flex items-center justify-between">
          <div class="space-y-1">
            <p class="text-sm font-medium text-muted-foreground">Unused</p>
            <p class="text-2xl font-bold text-gray-600">
              {dashboardStats().unusedVolumes}
            </p>
          </div>
          <div
            class="flex h-10 w-10 items-center justify-center rounded-lg bg-gray-600/10 text-gray-600"
          >
            <Archive class="h-5 w-5" />
          </div>
        </div>
      </Card.Content>
    </Card.Root>

    <Card.Root>
      <Card.Content class="p-6">
        <div class="flex items-center justify-between">
          <div class="space-y-1">
            <p class="text-sm font-medium text-muted-foreground">Total Size</p>
            <p class="text-2xl font-bold">{volumesStore.formatVolumeSize(dashboardStats().totalSize)}</p>
          </div>
          <div
            class="flex h-10 w-10 items-center justify-center rounded-lg bg-blue-600/10 text-blue-600"
          >
            <Database class="h-5 w-5" />
          </div>
        </div>
      </Card.Content>
    </Card.Root>
  </div>

  <Card.Root>
    <Card.Content class="p-4">
      <div class="flex flex-col gap-4 sm:flex-row sm:items-center">
        <div class="relative flex-1">
          <Search
            class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground"
          />
          <Input
            placeholder="Search volumes by name, driver, or mount point..."
            bind:value={searchTerm}
            class="pl-10"
          />
        </div>

        <Select.Root type="single" bind:value={usageFilter}>
          <Select.Trigger class="w-full sm:w-[180px]">
            <Filter class="mr-2 h-4 w-4" />
            <span class="truncate">
              {usageFilter === "all"
                ? "All Volumes"
                : usageFilter === "used"
                  ? "In Use"
                  : usageFilter === "unused"
                    ? "Unused"
                    : usageFilter === "local"
                      ? "Local"
                      : usageFilter === "external"
                        ? "External"
                        : "All Volumes"}
            </span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="all" label="All Volumes">All Volumes</Select.Item>
            <Select.Item value="used" label="In Use">In Use</Select.Item>
            <Select.Item value="unused" label="Unused">Unused</Select.Item>
            <Select.Item value="local" label="Local">Local</Select.Item>
            <Select.Item value="external" label="External">External</Select.Item>
          </Select.Content>
        </Select.Root>

        <Select.Root type="single" bind:value={sortBy}>
          <Select.Trigger class="w-full sm:w-[140px]">
            <span class="truncate">
              Sort by {sortBy === "name" ? "Name" : sortBy === "driver" ? "Driver" : sortBy === "created" ? "Created" : sortBy === "size" ? "Size" : "Usage"}
            </span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="name">Name</Select.Item>
            <Select.Item value="driver">Driver</Select.Item>
            <Select.Item value="created">Created</Select.Item>
            <Select.Item value="size">Size</Select.Item>
            <Select.Item value="usage">Usage</Select.Item>
          </Select.Content>
        </Select.Root>
      </div>
    </Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-2">
        <HardDrive class="h-5 w-5" />
        Volume Storage
      </Card.Title>
      <Card.Description>
        {#if isLoadingVolumes}
          Loading volumes...
        {:else}
          {filteredVolumes().length} of {volumes.length} volumes
          {#if usageFilter !== "all"}
            • Filtered by {usageFilter}
          {/if}
          {#if searchTerm.trim()}
            • Search: "{searchTerm}"
          {/if}
        {/if}
      </Card.Description>
    </Card.Header>

    <Card.Content class="p-0">
      {#if isLoadingVolumes}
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
      {:else if filteredVolumes().length === 0}
        <div class="flex flex-col items-center justify-center py-12 text-center">
          <HardDrive class="mb-4 h-12 w-12 text-muted-foreground/50" />
          <h3 class="mb-2 text-lg font-semibold">No volumes found</h3>
          <p class="mb-4 text-sm text-muted-foreground max-w-md">
            {searchTerm || usageFilter !== "all"
              ? "No volumes match your current filters. Try adjusting your search or filter criteria."
              : connectionStatus.connected
                ? "No volumes are currently available. Create your first volume to get started."
                : "Connect to Docker to see your volumes."}
          </p>
          {#if searchTerm || usageFilter !== "all"}
            <Button
              variant="outline"
              size="sm"
              onclick={() => {
                searchTerm = "";
                usageFilter = "all";
              }}
            >
              Clear Filters
            </Button>
          {:else if connectionStatus.connected}
            <p class="text-sm text-muted-foreground">Use Docker CLI to create volumes, then manage them here.</p>
          {/if}
        </div>
      {:else}
        <div class="overflow-x-auto">
          <Table.Root>
            <Table.Header>
              <Table.Row>
                <Table.Head class="min-w-[200px]">Volume Name</Table.Head>
                <Table.Head class="min-w-[100px]">Driver</Table.Head>
                <Table.Head class="min-w-[100px]">Status</Table.Head>
                <Table.Head class="min-w-[80px]">Size</Table.Head>
                <Table.Head class="min-w-[80px]">Usage</Table.Head>
                <Table.Head class="min-w-[100px]">Created</Table.Head>
                <Table.Head class="min-w-[200px]">Mount Point</Table.Head>
                <Table.Head class="w-[100px] text-right">Actions</Table.Head>
              </Table.Row>
            </Table.Header>
            <Table.Body>
              {#each filteredVolumes() as volume (volume.name)}
                {@const statusBadge = getStatusBadge(volume)}
                {@const StatusIcon = statusBadge.icon}
                {@const driverBadge = getDriverBadge(volume.driver)}
                {@const DriverIcon = driverBadge.icon}
                {@const isOperationInProgress = volumeOperationInProgress?.some(op => op.includes(volume.name))}

                <Table.Row class="group hover:bg-muted/50">
                  <Table.Cell class="font-medium">
                    <div class="flex items-center gap-3">
                      <div
                        class="flex h-8 w-8 items-center justify-center rounded-lg bg-muted transition-colors group-hover:bg-background"
                      >
                        <HardDrive class="h-4 w-4" />
                      </div>
                      <div class="min-w-0 flex-1">
                        <div class="font-medium truncate" title={volume.name}>
                          {volume.name}
                        </div>
                        {#if volumesStore.hasVolumeLabels(volume)}
                          <div class="text-xs text-muted-foreground">
                            {Object.keys(volumesStore.getVolumeLabels(volume)).length} label{Object.keys(volumesStore.getVolumeLabels(volume)).length !== 1 ? 's' : ''}
                          </div>
                        {/if}
                      </div>
                    </div>
                  </Table.Cell>

                  <Table.Cell>
                    <Badge variant={driverBadge.variant} class="{driverBadge.class} gap-1 font-medium">
                      <DriverIcon class="h-3 w-3" />
                      {volume.driver}
                    </Badge>
                  </Table.Cell>

                  <Table.Cell>
                    <Badge
                      variant={statusBadge.variant}
                      class="{statusBadge.class} gap-1.5 font-medium"
                    >
                      <StatusIcon class="h-3 w-3" />
                      {statusBadge.text}
                    </Badge>
                  </Table.Cell>

                  <Table.Cell class="text-muted-foreground font-mono">
                    <div class="flex items-center gap-1">
                      <Database class="h-3 w-3" />
                      <span class="text-sm">
                        {volumesStore.formatVolumeSize(volume.usage_data?.size)}
                      </span>
                    </div>
                  </Table.Cell>

                  <Table.Cell class="text-muted-foreground">
                    <div class="flex items-center gap-1">
                      <FolderOpen class="h-3 w-3" />
                      <span class="text-sm">
                        {volume.usage_data?.ref_count || 0} ref{(volume.usage_data?.ref_count || 0) !== 1 ? 's' : ''}
                      </span>
                    </div>
                  </Table.Cell>

                  <Table.Cell class="text-muted-foreground">
                    <div class="flex items-center gap-1">
                      <Clock class="h-3 w-3" />
                      <span class="text-sm" title={new Date(volume.created_at).toLocaleString()}>
                        {volumesStore.formatVolumeCreated(volume.created_at)}
                      </span>
                    </div>
                  </Table.Cell>

                  <Table.Cell>
                    <div class="font-mono text-sm text-muted-foreground truncate" title={volume.mountpoint}>
                      {volume.mountpoint}
                    </div>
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
                        <DropdownMenu.Item onclick={() => handleInspectVolume(volume)}>
                          <Settings class="mr-2 h-4 w-4" />
                          Inspect
                        </DropdownMenu.Item>
                        <DropdownMenu.Item onclick={() => handleExportVolume(volume)}>
                          <Download class="mr-2 h-4 w-4" />
                          Export
                        </DropdownMenu.Item>
                        <DropdownMenu.Item onclick={() => handleImportVolume(volume)}>
                          <Upload class="mr-2 h-4 w-4" />
                          Import
                        </DropdownMenu.Item>

                        <DropdownMenu.Separator />

                        <DropdownMenu.Item
                          class="text-destructive focus:text-destructive"
                          onclick={() => handleVolumeAction("remove", volume)}
                          disabled={volumesStore.isVolumeInUse(volume)}
                        >
                          <Trash2 class="mr-2 h-4 w-4" />
                          Remove
                        </DropdownMenu.Item>
                        {#if volumesStore.isVolumeInUse(volume)}
                          <DropdownMenu.Item
                            class="text-destructive focus:text-destructive"
                            onclick={() => handleVolumeAction("remove", volume, { force: true })}
                          >
                            <Trash2 class="mr-2 h-4 w-4" />
                            Force Remove
                          </DropdownMenu.Item>
                        {/if}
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
</div>

<CreateVolumeDialog
  open={createVolumeOpen}
  onOpenChange={(open) => {
    createVolumeOpen = open;
  }}
/>

<Dialog.Root bind:open={exportDialogOpen}>
  <Dialog.Content class="sm:max-w-[425px]">
    <Dialog.Header>
      <Dialog.Title>Export Volume</Dialog.Title>
      <Dialog.Description>
        Export "{selectedVolumeForBackup?.name}" to a compressed tar archive.
      </Dialog.Description>
    </Dialog.Header>
    <div class="grid gap-4 py-4">
      <div class="grid gap-2">
        <Label for="export-path">Output Path</Label>
        <Input
          id="export-path"
          bind:value={exportPath}
          placeholder="~/Desktop/volume-backup.tar.gz"
        />
        <p class="text-xs text-muted-foreground">
          The full file path where the backup archive will be saved.
        </p>
      </div>
    </div>
    <Dialog.Footer>
      <Button variant="outline" onclick={() => exportDialogOpen = false} disabled={isExporting}>
        Cancel
      </Button>
      <Button onclick={handleExportConfirm} disabled={isExporting || !exportPath.trim()}>
        {#if isExporting}
          <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          Exporting...
        {:else}
          <Download class="mr-2 h-4 w-4" />
          Export
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={importDialogOpen}>
  <Dialog.Content class="sm:max-w-[425px]">
    <Dialog.Header>
      <Dialog.Title>Import Volume</Dialog.Title>
      <Dialog.Description>
        Import data into "{selectedVolumeForBackup?.name}" from a compressed tar archive.
      </Dialog.Description>
    </Dialog.Header>
    <div class="grid gap-4 py-4">
      <div class="grid gap-2">
        <Label for="import-path">Input File Path</Label>
        <Input
          id="import-path"
          bind:value={importPath}
          placeholder="~/Desktop/volume-backup.tar.gz"
        />
        <p class="text-xs text-muted-foreground">
          The full file path of the backup archive to restore.
        </p>
      </div>
    </div>
    <Dialog.Footer>
      <Button variant="outline" onclick={() => importDialogOpen = false} disabled={isImporting}>
        Cancel
      </Button>
      <Button onclick={handleImportConfirm} disabled={isImporting || !importPath.trim()}>
        {#if isImporting}
          <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          Importing...
        {:else}
          <Upload class="mr-2 h-4 w-4" />
          Import
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
