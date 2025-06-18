<script lang="ts">
import {
	AlertCircle,
	Archive,
	Calendar,
	CheckCircle2,
	Clock,
	Container,
	Download,
	Filter,
	GitCompare,
	Hammer,
	HardDrive,
	Image,
	Layers,
	MoreHorizontal,
	Play,
	Plus,
	RefreshCw,
	Search,
	Shield,
	Tag,
	Trash2,
} from "lucide-svelte";
import { onDestroy, onMount } from "svelte";
import { _ } from "svelte-i18n";

import * as Alert from "$lib/components/ui/alert";
import * as AlertDialog from "$lib/components/ui/alert-dialog";
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import * as Card from "$lib/components/ui/card";
import { Checkbox } from "$lib/components/ui/checkbox";
import * as DropdownMenu from "$lib/components/ui/dropdown-menu";
import { Input } from "$lib/components/ui/input";
import * as Select from "$lib/components/ui/select";
import { Separator } from "$lib/components/ui/separator";
import { Skeleton } from "$lib/components/ui/skeleton";
import * as Table from "$lib/components/ui/table";

import {
	BuildImageDialog,
	BuildxDialog,
	ImageDiffDialog,
	ImageLayerExplorer,
	PullImageDialog,
	RegistryBrowser,
	SbomDialog,
	TagImageDialog,
	VulnerabilityScanDialog,
} from "$lib/components/containers";
import { pruneImages } from "$lib/services/tauri-commands";
import { dockerStore } from "$lib/stores/docker.svelte";
import { imagesStore } from "$lib/stores/images.svelte";
import type { ImageSummary } from "$lib/types/image";
import { toast } from "svelte-sonner";

let searchTerm = $state("");

let scanDialogOpen = $state(false);
let scanImageRef = $state("");
let scanImageName = $state("");

let sbomDialogOpen = $state(false);
let sbomImageRef = $state("");
let sbomImageName = $state("");

let diffDialogOpen = $state(false);
let diffImageId1 = $state("");
let diffImageName1 = $state("");
let diffImageId2 = $state("");
let diffImageName2 = $state("");
let usageFilter = $state<string>("all");
let sortBy = $state("name");

let selectedImageIds = $state<Set<string>>(new Set());

let pruneDialogOpen = $state(false);
let pruneDanglingOnly = $state(true);
let isPruning = $state(false);

let bulkRemoveDialogOpen = $state(false);
let isBulkRemoving = $state(false);

const images = $derived(imagesStore.images);
const isLoadingImages = $derived(imagesStore.isLoadingImages);
const imageError = $derived(imagesStore.imageError);
const imageOperationInProgress = $derived(imagesStore.imageOperationInProgress);
const connectionStatus = $derived(dockerStore.connectionStatus);

$effect(() => {
	imagesStore.setImageSearchTerm(searchTerm);
});

$effect(() => {
	imagesStore.setImageFilter(usageFilter);
});

$effect(() => {
	imagesStore.setImageSortBy(sortBy);
});

const filteredImages = $derived(() => {
	let filtered = images;

	if (usageFilter !== "all") {
		filtered = filtered.filter((image) => {
			switch (usageFilter) {
				case "used":
					return imagesStore.isImageInUse(image);
				case "unused":
					return !imagesStore.isImageInUse(image);
				case "tagged":
					return (
						image.repo_tags &&
						image.repo_tags.length > 0 &&
						!image.repo_tags.includes("<none>:<none>")
					);
				case "untagged":
					return (
						!image.repo_tags ||
						image.repo_tags.length === 0 ||
						image.repo_tags.includes("<none>:<none>")
					);
				default:
					return true;
			}
		});
	}

	if (searchTerm.trim()) {
		const term = searchTerm.toLowerCase();
		filtered = filtered.filter((image) => {
			const repoTags = image.repo_tags?.join(" ").toLowerCase() || "";
			const imageId = image.id.toLowerCase();
			return repoTags.includes(term) || imageId.includes(term);
		});
	}

	const sorted = [...filtered];
	sorted.sort((a, b) => {
		switch (sortBy) {
			case "name": {
				const aName = imagesStore.getImageDisplayName(a);
				const bName = imagesStore.getImageDisplayName(b);
				return aName.localeCompare(bName);
			}
			case "size":
				return b.size - a.size;
			case "created":
				return b.created - a.created;
			case "containers":
				return b.containers - a.containers;
			default:
				return 0;
		}
	});

	return sorted;
});

const dashboardStats = $derived(() => {
	const totalImages = images.length;
	const usedImages = images.filter((img) =>
		imagesStore.isImageInUse(img),
	).length;
	const unusedImages = totalImages - usedImages;
	const totalSize = images.reduce((sum, img) => sum + img.size, 0);
	const taggedImages = images.filter(
		(img) =>
			img.repo_tags &&
			img.repo_tags.length > 0 &&
			!img.repo_tags.includes("<none>:<none>"),
	).length;

	return {
		totalImages,
		usedImages,
		unusedImages,
		totalSize,
		taggedImages,
		untaggedImages: totalImages - taggedImages,
	};
});

const selectedCount = $derived(selectedImageIds.size);
const allFilteredSelected = $derived(() => {
	const filtered = filteredImages();
	return (
		filtered.length > 0 && filtered.every((img) => selectedImageIds.has(img.id))
	);
});

function toggleSelectAll() {
	const filtered = filteredImages();
	if (allFilteredSelected()) {
		selectedImageIds = new Set();
	} else {
		selectedImageIds = new Set(filtered.map((img) => img.id));
	}
}

function toggleSelectImage(imageId: string) {
	const newSet = new Set(selectedImageIds);
	if (newSet.has(imageId)) {
		newSet.delete(imageId);
	} else {
		newSet.add(imageId);
	}
	selectedImageIds = newSet;
}

function clearSelection() {
	selectedImageIds = new Set();
}

function handleScanImage(image: ImageSummary) {
	scanImageRef = image.id;
	scanImageName = imagesStore.getImageDisplayName(image);
	scanDialogOpen = true;
}

function handleSbomImage(image: ImageSummary) {
	sbomImageRef = image.id;
	sbomImageName = imagesStore.getImageDisplayName(image);
	sbomDialogOpen = true;
}

function openCompareDialog() {
	const ids = [...selectedImageIds];
	if (ids.length !== 2) return;
	const images = filteredImages();
	const img1 = images.find((i: ImageSummary) => i.id === ids[0]);
	const img2 = images.find((i: ImageSummary) => i.id === ids[1]);
	if (!img1 || !img2) return;
	diffImageId1 = img1.id;
	diffImageName1 = imagesStore.getImageDisplayName(img1);
	diffImageId2 = img2.id;
	diffImageName2 = imagesStore.getImageDisplayName(img2);
	diffDialogOpen = true;
}

async function handleBulkRemove() {
	isBulkRemoving = true;
	const idsToRemove = [...selectedImageIds];
	let successCount = 0;
	let failCount = 0;

	for (const id of idsToRemove) {
		try {
			const success = await imagesStore.performImageAction("remove", id);
			if (success) {
				successCount++;
			} else {
				failCount++;
			}
		} catch (error) {
			failCount++;
			console.error(`Failed to remove image ${id}:`, error);
		}
	}

	if (successCount > 0) {
		toast.success(
			`Removed ${successCount} image${successCount !== 1 ? "s" : ""} successfully`,
		);
	}
	if (failCount > 0) {
		toast.error(
			`Failed to remove ${failCount} image${failCount !== 1 ? "s" : ""}`,
		);
	}

	selectedImageIds = new Set();
	isBulkRemoving = false;
	bulkRemoveDialogOpen = false;
}

function getStatusBadge(image: ImageSummary) {
	const inUse = imagesStore.isImageInUse(image);
	const isTagged =
		image.repo_tags &&
		image.repo_tags.length > 0 &&
		!image.repo_tags.includes("<none>:<none>");

	if (inUse) {
		return {
			variant: "default" as const,
			class: "bg-green-600 text-white hover:bg-green-700",
			icon: CheckCircle2,
			text: "In Use",
		};
	}
	if (isTagged) {
		return {
			variant: "secondary" as const,
			class: "bg-gray-500 text-white hover:bg-gray-600",
			icon: Archive,
			text: "Available",
		};
	}
	return {
		variant: "outline" as const,
		class: "border-yellow-500 text-yellow-600",
		icon: Clock,
		text: "Dangling",
	};
}

async function handleImageAction(
	action: "remove" | "pull",
	image: ImageSummary,
	options?: { force?: boolean; tag?: string },
) {
	try {
		const imageIdentifier =
			action === "remove" ? image.id : imagesStore.getImageDisplayName(image);
		const success = await imagesStore.performImageAction(
			action,
			imageIdentifier,
			options,
		);

		if (success) {
			toast.success(
				`Successfully ${action === "remove" ? "removed" : "pulled"} image ${imagesStore.getImageDisplayName(image)}`,
			);
		} else {
			throw new Error(imageError || `Failed to ${action} image`);
		}
	} catch (error: any) {
		console.error(`Failed to ${action} image:`, error);
		toast.error(`Failed to ${action} image: ${error.message}`);
	}
}

async function handlePruneImages() {
	isPruning = true;
	try {
		const result = await pruneImages(pruneDanglingOnly);
		const sizeStr = formatBytes(result.space_reclaimed);
		toast.success(
			`Pruned ${result.items_deleted.length} image${result.items_deleted.length !== 1 ? "s" : ""}, reclaimed ${sizeStr}`,
		);
		await imagesStore.loadImages(true);
	} catch (error: any) {
		console.error("Failed to prune images:", error);
		toast.error(`Failed to prune images: ${error.message || error}`);
	} finally {
		isPruning = false;
		pruneDialogOpen = false;
	}
}

function formatBytes(bytes: number): string {
	if (bytes === 0) return "0 B";
	const k = 1024;
	const sizes = ["B", "KB", "MB", "GB", "TB"];
	const i = Math.floor(Math.log(bytes) / Math.log(k));
	return `${(bytes / k ** i).toFixed(1)} ${sizes[i]}`;
}

async function handleRefresh() {
	try {
		await imagesStore.loadImages(true);
		toast.success("Images refreshed successfully");
	} catch (error) {
		console.error("Failed to refresh images:", error);
		toast.error("Failed to refresh images");
	}
}

function handlePullImage() {
	toast.info("Pull image - abhi wire karna baaki hai");
}

let buildxDialogOpen = $state(false);

function handleBuildImage() {
	buildxDialogOpen = true;
}

onMount(async () => {
	if (images.length === 0 && !isLoadingImages) {
		await imagesStore.loadImages(true);
	}

	imagesStore.startAutoRefresh(10000);
});

onDestroy(() => {
	imagesStore.stopAutoRefresh();
});
</script>

<svelte:head>
  <title>Images - DocSee</title>
</svelte:head>

<div class="space-y-6 page-enter">
  <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
    <div class="space-y-1">
      <h1 class="text-3xl font-bold tracking-tight">{$_('images.title')}</h1>
      <p class="text-muted-foreground">
        Manage and monitor your Docker images and repositories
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
          <span class="text-muted-foreground">{filteredImages().length} images</span>
        </div>
      {/if}
    </div>

    <div class="flex items-center gap-3">
      <Button variant="outline" size="sm" onclick={handleRefresh} disabled={isLoadingImages}>
        <RefreshCw class="mr-2 h-4 w-4 {isLoadingImages ? 'animate-spin' : ''}" />
        Refresh
      </Button>
      <Button variant="outline" size="sm" onclick={() => { pruneDialogOpen = true; }}>
        <Trash2 class="mr-2 h-4 w-4" />
        Prune Images
      </Button>
      <Button variant="outline" size="sm" onclick={handlePullImage}>
        <Download class="mr-2 h-4 w-4" />
        {$_('images.pull')}
      </Button>
      <Button size="sm" onclick={handleBuildImage}>
        <Plus class="mr-2 h-4 w-4" />
        Build Image
      </Button>
    </div>
  </div>

  {#if selectedCount > 0}
    <Card.Root>
      <Card.Content class="p-4">
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-3">
            <Badge variant="secondary" class="text-sm">
              {selectedCount} image{selectedCount !== 1 ? 's' : ''} selected
            </Badge>
            <Button variant="ghost" size="sm" onclick={clearSelection}>
              Clear Selection
            </Button>
          </div>
          <div class="flex items-center gap-2">
            <Button
              variant="destructive"
              size="sm"
              onclick={() => { bulkRemoveDialogOpen = true; }}
              disabled={isBulkRemoving}
            >
              {#if isBulkRemoving}
                <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
              {:else}
                <Trash2 class="mr-2 h-4 w-4" />
              {/if}
              Remove Selected ({selectedCount})
            </Button>
            {#if selectedCount === 2}
              <Button variant="outline" size="sm" onclick={openCompareDialog}>
                <GitCompare class="mr-2 h-4 w-4" />
                Compare
              </Button>
            {/if}
          </div>
        </div>
      </Card.Content>
    </Card.Root>
  {/if}

  {#if imageError}
    <Alert.Root variant="destructive">
      <AlertCircle class="h-4 w-4" />
      <Alert.Title>Error</Alert.Title>
      <Alert.Description>{imageError}</Alert.Description>
    </Alert.Root>
  {/if}

  <div class="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
    <Card.Root class="card-lift">
      <Card.Content class="p-6">
        <div class="flex items-center justify-between">
          <div class="space-y-1">
            <p class="text-sm font-medium text-muted-foreground">
              Total Images
            </p>
            <p class="text-2xl font-bold">{dashboardStats().totalImages}</p>
          </div>
          <div
            class="flex h-10 w-10 items-center justify-center rounded-lg bg-primary/10 text-primary"
          >
            <Image class="h-5 w-5" />
          </div>
        </div>
      </Card.Content>
    </Card.Root>

    <Card.Root class="card-lift">
      <Card.Content class="p-6">
        <div class="flex items-center justify-between">
          <div class="space-y-1">
            <p class="text-sm font-medium text-muted-foreground">In Use</p>
            <p class="text-2xl font-bold text-green-600">
              {dashboardStats().usedImages}
            </p>
          </div>
          <div
            class="flex h-10 w-10 items-center justify-center rounded-lg bg-green-600/10 text-green-600"
          >
            <Container class="h-5 w-5" />
          </div>
        </div>
      </Card.Content>
    </Card.Root>

    <Card.Root class="card-lift">
      <Card.Content class="p-6">
        <div class="flex items-center justify-between">
          <div class="space-y-1">
            <p class="text-sm font-medium text-muted-foreground">Unused</p>
            <p class="text-2xl font-bold text-gray-600">
              {dashboardStats().unusedImages}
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

    <Card.Root class="card-lift">
      <Card.Content class="p-6">
        <div class="flex items-center justify-between">
          <div class="space-y-1">
            <p class="text-sm font-medium text-muted-foreground">Total Size</p>
            <p class="text-2xl font-bold">{imagesStore.formatImageSize(dashboardStats().totalSize)}</p>
          </div>
          <div
            class="flex h-10 w-10 items-center justify-center rounded-lg bg-blue-600/10 text-blue-600"
          >
            <HardDrive class="h-5 w-5" />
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
            placeholder={$_('images.search_placeholder')}
            bind:value={searchTerm}
            class="pl-10"
          />
        </div>

        <Select.Root type="single" bind:value={usageFilter}>
          <Select.Trigger class="w-full sm:w-[180px]">
            <Filter class="mr-2 h-4 w-4" />
            <span class="truncate">
              {usageFilter === "all"
                ? "All Images"
                : usageFilter === "used"
                  ? "In Use"
                  : usageFilter === "unused"
                    ? "Unused"
                    : usageFilter === "tagged"
                      ? "Tagged"
                      : usageFilter === "untagged"
                        ? "Untagged"
                        : "All Images"}
            </span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="all" label="All Images">All Images</Select.Item>
            <Select.Item value="used" label="In Use">In Use</Select.Item>
            <Select.Item value="unused" label="Unused">Unused</Select.Item>
            <Select.Item value="tagged" label="Tagged">Tagged</Select.Item>
            <Select.Item value="untagged" label="Untagged">Untagged</Select.Item>
          </Select.Content>
        </Select.Root>

        <Select.Root type="single" bind:value={sortBy}>
          <Select.Trigger class="w-full sm:w-[140px]">
            <span class="truncate">
              Sort by {sortBy === "name" ? "Name" : sortBy === "size" ? "Size" : sortBy === "created" ? "Created" : "Containers"}
            </span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="name">Name</Select.Item>
            <Select.Item value="size">Size</Select.Item>
            <Select.Item value="created">Created</Select.Item>
            <Select.Item value="containers">Containers</Select.Item>
          </Select.Content>
        </Select.Root>
      </div>
    </Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-2">
        <Image class="h-5 w-5" />
        Image Repository
      </Card.Title>
      <Card.Description>
        {#if isLoadingImages}
          Loading images...
        {:else}
          {filteredImages().length} of {images.length} images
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
      {#if isLoadingImages}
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
      {:else if filteredImages().length === 0}
        <div class="flex flex-col items-center justify-center py-12 text-center">
          <Image class="mb-4 h-12 w-12 text-muted-foreground/50" />
          <h3 class="mb-2 text-lg font-semibold">No images found</h3>
          <p class="mb-4 text-sm text-muted-foreground max-w-md">
            {searchTerm || usageFilter !== "all"
              ? "No images match your current filters. Try adjusting your search or filter criteria."
              : connectionStatus.connected
                ? "No images are currently available. Pull or build your first image to get started."
                : "Connect to Docker to see your images."}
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
            <div class="flex gap-2">
              <Button size="sm" onclick={handlePullImage}>
                <Download class="mr-2 h-4 w-4" />
                {$_('images.pull')}
              </Button>
              <Button variant="outline" size="sm" onclick={handleBuildImage}>
                <Plus class="mr-2 h-4 w-4" />
                Build Image
              </Button>
            </div>
          {/if}
        </div>
      {:else}
        <div class="overflow-x-auto">
          <Table.Root>
            <Table.Header>
              <Table.Row>
                <Table.Head class="w-[40px]">
                  <Checkbox
                    checked={allFilteredSelected()}
                    onCheckedChange={toggleSelectAll}
                    aria-label="Select all images"
                  />
                </Table.Head>
                <Table.Head class="min-w-[200px]">Repository</Table.Head>
                <Table.Head class="min-w-[100px]">Tag</Table.Head>
                <Table.Head class="min-w-[120px]">Image ID</Table.Head>
                <Table.Head class="min-w-[100px]">Created</Table.Head>
                <Table.Head class="min-w-[80px]">Size</Table.Head>
                <Table.Head class="min-w-[100px]">Status</Table.Head>
                <Table.Head class="w-[100px] text-right">Actions</Table.Head>
              </Table.Row>
            </Table.Header>
            <Table.Body>
              {#each filteredImages() as image (image.id)}
                {@const statusBadge = getStatusBadge(image)}
                {@const StatusIcon = statusBadge.icon}
                {@const displayName = imagesStore.getImageDisplayName(image)}
                {@const repository = imagesStore.getImageRepository(image)}
                {@const tag = imagesStore.getImageTag(image)}
                {@const isOperationInProgress = imageOperationInProgress?.some(op => op.includes(image.id))}
                {@const isSelected = selectedImageIds.has(image.id)}

                <Table.Row class="group hover:bg-muted/50 {isSelected ? 'bg-muted/30' : ''}">
                  <Table.Cell>
                    <Checkbox
                      checked={isSelected}
                      onCheckedChange={() => toggleSelectImage(image.id)}
                      aria-label="Select image {displayName}"
                    />
                  </Table.Cell>

                  <Table.Cell class="font-medium">
                    <div class="flex items-center gap-3">
                      <div
                        class="flex h-8 w-8 items-center justify-center rounded-lg bg-muted transition-colors group-hover:bg-background"
                      >
                        <Image class="h-4 w-4" />
                      </div>
                      <div class="min-w-0 flex-1">
                        <div class="font-medium truncate" title={repository}>
                          {repository}
                        </div>
                        {#if image.containers > 0}
                          <div class="text-xs text-muted-foreground">
                            {image.containers} container{image.containers !== 1 ? 's' : ''}
                          </div>
                        {/if}
                      </div>
                    </div>
                  </Table.Cell>

                  <Table.Cell>
                    <Badge variant="outline" class="gap-1 font-mono">
                      <Tag class="h-3 w-3" />
                      {tag}
                    </Badge>
                  </Table.Cell>

                  <Table.Cell>
                    <div class="font-mono text-sm text-muted-foreground truncate" title={image.id}>
                      {image.id.substring(7, 19)}
                    </div>
                  </Table.Cell>

                  <Table.Cell class="text-muted-foreground">
                    <div class="flex items-center gap-1">
                      <Calendar class="h-3 w-3" />
                      <span class="text-sm" title={new Date(image.created * 1000).toLocaleString()}>
                        {imagesStore.formatImageCreated(image.created)}
                      </span>
                    </div>
                  </Table.Cell>

                  <Table.Cell class="text-muted-foreground font-mono">
                    <div class="flex items-center gap-1">
                      <HardDrive class="h-3 w-3" />
                      <span class="text-sm">
                        {imagesStore.formatImageSize(image.size)}
                      </span>
                    </div>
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
                        <DropdownMenu.Item>
                          <Play class="mr-2 h-4 w-4" />
                          Run Container
                        </DropdownMenu.Item>

                        <DropdownMenu.Separator />

                        <DropdownMenu.Item>
                          <Tag class="mr-2 h-4 w-4" />
                          Tag Image
                        </DropdownMenu.Item>
                        <DropdownMenu.Item>
                          <Download class="mr-2 h-4 w-4" />
                          Save Image
                        </DropdownMenu.Item>
                        <DropdownMenu.Item>
                          <Archive class="mr-2 h-4 w-4" />
                          Export
                        </DropdownMenu.Item>

                        <DropdownMenu.Item onclick={() => handleScanImage(image)}>
                          <Shield class="mr-2 h-4 w-4" />
                          Scan
                        </DropdownMenu.Item>
                        <DropdownMenu.Item onclick={() => handleSbomImage(image)}>
                          <Layers class="mr-2 h-4 w-4" />
                          SBOM
                        </DropdownMenu.Item>

                        <DropdownMenu.Separator />

                        <DropdownMenu.Item
                          class="text-destructive focus:text-destructive"
                          onclick={() => handleImageAction("remove", image)}
                          disabled={imagesStore.isImageInUse(image)}
                        >
                          <Trash2 class="mr-2 h-4 w-4" />
                          Remove
                        </DropdownMenu.Item>
                        {#if imagesStore.isImageInUse(image)}
                          <DropdownMenu.Item
                            class="text-destructive focus:text-destructive"
                            onclick={() => handleImageAction("remove", image, { force: true })}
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

<AlertDialog.Root bind:open={pruneDialogOpen}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>Prune Images</AlertDialog.Title>
      <AlertDialog.Description>
        This will remove unused Docker images and free up disk space. This action cannot be undone.
      </AlertDialog.Description>
    </AlertDialog.Header>
    <div class="py-4 space-y-3">
      <label class="flex items-center gap-3 cursor-pointer">
        <input
          type="radio"
          name="prune-mode"
          checked={pruneDanglingOnly}
          onchange={() => { pruneDanglingOnly = true; }}
          class="accent-primary"
        />
        <div>
          <div class="font-medium text-sm">Dangling images only</div>
          <div class="text-xs text-muted-foreground">Remove only untagged images not referenced by any container</div>
        </div>
      </label>
      <label class="flex items-center gap-3 cursor-pointer">
        <input
          type="radio"
          name="prune-mode"
          checked={!pruneDanglingOnly}
          onchange={() => { pruneDanglingOnly = false; }}
          class="accent-primary"
        />
        <div>
          <div class="font-medium text-sm">All unused images</div>
          <div class="text-xs text-muted-foreground">Remove all images not used by any container (more aggressive)</div>
        </div>
      </label>
    </div>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>Cancel</AlertDialog.Cancel>
      <AlertDialog.Action
        onclick={handlePruneImages}
        disabled={isPruning}
        class="bg-destructive text-destructive-foreground hover:bg-destructive/90"
      >
        {#if isPruning}
          <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          Pruning...
        {:else}
          <Trash2 class="mr-2 h-4 w-4" />
          Prune Images
        {/if}
      </AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>

<AlertDialog.Root bind:open={bulkRemoveDialogOpen}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>Remove {selectedCount} Image{selectedCount !== 1 ? 's' : ''}</AlertDialog.Title>
      <AlertDialog.Description>
        Are you sure you want to remove {selectedCount} selected image{selectedCount !== 1 ? 's' : ''}? This action cannot be undone. Images currently in use by containers may fail to be removed.
      </AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>Cancel</AlertDialog.Cancel>
      <AlertDialog.Action
        onclick={handleBulkRemove}
        disabled={isBulkRemoving}
        class="bg-destructive text-destructive-foreground hover:bg-destructive/90"
      >
        {#if isBulkRemoving}
          <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          Removing...
        {:else}
          <Trash2 class="mr-2 h-4 w-4" />
          Remove {selectedCount} Image{selectedCount !== 1 ? 's' : ''}
        {/if}
      </AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>

{#if scanDialogOpen}
  <VulnerabilityScanDialog
    open={scanDialogOpen}
    onOpenChange={(open) => (scanDialogOpen = open)}
    imageRef={scanImageRef}
    imageName={scanImageName}
  />
{/if}

{#if diffDialogOpen}
  <ImageDiffDialog
    open={diffDialogOpen}
    onOpenChange={(open) => (diffDialogOpen = open)}
    imageId1={diffImageId1}
    imageName1={diffImageName1}
    imageId2={diffImageId2}
    imageName2={diffImageName2}
  />
{/if}

<BuildxDialog
  open={buildxDialogOpen}
  onOpenChange={(open) => (buildxDialogOpen = open)}
/>

{#if sbomDialogOpen}
  <SbomDialog
    open={sbomDialogOpen}
    onOpenChange={(o) => (sbomDialogOpen = o)}
    imageRef={sbomImageRef}
    imageName={sbomImageName}
  />
{/if}
