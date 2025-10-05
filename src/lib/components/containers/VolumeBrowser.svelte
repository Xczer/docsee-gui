<script lang="ts">
import {
	AlertCircle,
	ArrowLeft,
	ChevronRight,
	File,
	FileText,
	Folder,
	FolderOpen,
	HardDrive,
	Loader2,
	RefreshCw,
	X,
} from "lucide-svelte";

import { Button } from "$lib/components/ui/button";
import * as Sheet from "$lib/components/ui/sheet";
import * as Table from "$lib/components/ui/table";
import * as Alert from "$lib/components/ui/alert";
import { ScrollArea } from "$lib/components/ui/scroll-area";
import { Skeleton } from "$lib/components/ui/skeleton";
import { Badge } from "$lib/components/ui/badge";
import { Separator } from "$lib/components/ui/separator";

import {
	browseVolume,
	readVolumeFile,
	type VolumeFileEntry,
} from "$lib/services/tauri-commands";
import { toast } from "svelte-sonner";

interface Props {
	open: boolean;
	onOpenChange: (open: boolean) => void;
	volumeName: string;
}

const { open, onOpenChange, volumeName }: Props = $props();

let currentPath = $state("/");
let entries = $state<VolumeFileEntry[]>([]);
let isLoading = $state(false);
let error = $state<string | null>(null);

let previewContent = $state<string | null>(null);
let previewFileName = $state<string>("");
let isLoadingPreview = $state(false);
let showPreview = $state(false);

// just the path split into clickable parts
const pathSegments = $derived(() => {
	if (currentPath === "/") return [];
	return currentPath
		.split("/")
		.filter((s) => s.length > 0);
});

// dirs on top, then files, both a-z
const sortedEntries = $derived(() => {
	const dirs = entries.filter((e) => e.is_dir).sort((a, b) => a.name.localeCompare(b.name));
	const files = entries.filter((e) => !e.is_dir).sort((a, b) => a.name.localeCompare(b.name));
	return [...dirs, ...files];
});

async function loadDirectory(path: string) {
	isLoading = true;
	error = null;
	showPreview = false;

	try {
		entries = await browseVolume(volumeName, path);
		currentPath = path;
	} catch (err: any) {
		console.error("Failed to browse volume:", err);
		error = typeof err === "string" ? err : err?.message || "Failed to browse volume contents";
		entries = [];
	} finally {
		isLoading = false;
	}
}

function navigateToDir(dirName: string) {
	const newPath = currentPath === "/" ? `/${dirName}` : `${currentPath}/${dirName}`;
	loadDirectory(newPath);
}

function navigateToBreadcrumb(index: number) {
	if (index < 0) {
		loadDirectory("/");
		return;
	}
	const segments = pathSegments();
	const newPath = "/" + segments.slice(0, index + 1).join("/");
	loadDirectory(newPath);
}

function navigateUp() {
	if (currentPath === "/") return;
	const segments = pathSegments();
	if (segments.length <= 1) {
		loadDirectory("/");
	} else {
		const newPath = "/" + segments.slice(0, -1).join("/");
		loadDirectory(newPath);
	}
}

async function previewFile(fileName: string) {
	isLoadingPreview = true;
	previewFileName = fileName;
	previewContent = null;
	showPreview = true;

	try {
		const filePath = currentPath === "/" ? `/${fileName}` : `${currentPath}/${fileName}`;
		previewContent = await readVolumeFile(volumeName, filePath);
	} catch (err: any) {
		console.error("Failed to read file:", err);
		previewContent = null;
		toast.error(`Failed to read file: ${typeof err === "string" ? err : err?.message || "Unknown error"}`);
		showPreview = false;
	} finally {
		isLoadingPreview = false;
	}
}

function handleEntryClick(entry: VolumeFileEntry) {
	if (entry.is_dir) {
		navigateToDir(entry.name);
	} else {
		previewFile(entry.name);
	}
}

function formatSize(size: string): string {
	const num = Number.parseInt(size, 10);
	if (Number.isNaN(num)) return size;
	if (num < 1024) return `${num} B`;
	if (num < 1024 * 1024) return `${(num / 1024).toFixed(1)} KB`;
	if (num < 1024 * 1024 * 1024) return `${(num / (1024 * 1024)).toFixed(1)} MB`;
	return `${(num / (1024 * 1024 * 1024)).toFixed(1)} GB`;
}

// reset to root each time a new volume opens
$effect(() => {
	if (open && volumeName) {
		currentPath = "/";
		entries = [];
		error = null;
		showPreview = false;
		previewContent = null;
		loadDirectory("/");
	}
});
</script>

<Sheet.Root {open} {onOpenChange}>
	<Sheet.Content side="right" class="w-full sm:max-w-3xl flex flex-col">
		<Sheet.Header class="space-y-4 flex-shrink-0">
			<div class="flex items-center justify-between">
				<div class="space-y-1">
					<Sheet.Title class="flex items-center gap-2">
						<FolderOpen class="h-5 w-5" />
						Browse Volume
					</Sheet.Title>
					<Sheet.Description>
						Exploring contents of <span class="font-mono font-medium">{volumeName}</span>
					</Sheet.Description>
				</div>

				<div class="flex items-center gap-2">
					<Button
						variant="outline"
						size="sm"
						onclick={() => loadDirectory(currentPath)}
						disabled={isLoading}
					>
						<RefreshCw class="mr-2 h-4 w-4 {isLoading ? 'animate-spin' : ''}" />
						Refresh
					</Button>
				</div>
			</div>

			<!-- Breadcrumb Navigation -->
			<div class="flex items-center gap-1 text-sm flex-wrap">
				{#if currentPath !== "/"}
					<Button variant="ghost" size="icon" class="h-7 w-7" onclick={navigateUp}>
						<ArrowLeft class="h-4 w-4" />
					</Button>
				{/if}

				<button
					class="flex items-center gap-1 rounded px-2 py-1 text-sm font-medium hover:bg-muted transition-colors"
					onclick={() => navigateToBreadcrumb(-1)}
				>
					<HardDrive class="h-3.5 w-3.5" />
					<span>/</span>
				</button>

				{#each pathSegments() as segment, i}
					<ChevronRight class="h-3.5 w-3.5 text-muted-foreground" />
					<button
						class="rounded px-2 py-1 text-sm hover:bg-muted transition-colors {i === pathSegments().length - 1 ? 'font-medium' : 'text-muted-foreground'}"
						onclick={() => navigateToBreadcrumb(i)}
					>
						{segment}
					</button>
				{/each}
			</div>
		</Sheet.Header>

		<Separator class="my-2" />

		<div class="flex-1 overflow-hidden">
			{#if error}
				<Alert.Root variant="destructive" class="m-4">
					<AlertCircle class="h-4 w-4" />
					<Alert.Title>Error</Alert.Title>
					<Alert.Description>{error}</Alert.Description>
				</Alert.Root>
			{:else if isLoading}
				<div class="p-4 space-y-3">
					{#each Array(6) as _}
						<div class="flex items-center space-x-3">
							<Skeleton class="h-5 w-5 rounded" />
							<Skeleton class="h-4 w-[200px]" />
							<Skeleton class="h-4 w-[80px]" />
							<Skeleton class="h-4 w-[100px]" />
						</div>
					{/each}
				</div>
			{:else if showPreview}
				<div class="flex flex-col h-full">
					<div class="flex items-center justify-between px-4 py-2 border-b">
						<div class="flex items-center gap-2">
							<FileText class="h-4 w-4 text-muted-foreground" />
							<span class="font-mono text-sm font-medium">{previewFileName}</span>
						</div>
						<Button variant="ghost" size="icon" class="h-7 w-7" onclick={() => { showPreview = false; }}>
							<X class="h-4 w-4" />
						</Button>
					</div>

					{#if isLoadingPreview}
						<div class="flex items-center justify-center py-12">
							<Loader2 class="h-6 w-6 animate-spin text-muted-foreground" />
							<span class="ml-2 text-sm text-muted-foreground">Loading file...</span>
						</div>
					{:else if previewContent !== null}
						<ScrollArea class="flex-1 p-4">
							<pre class="text-sm font-mono whitespace-pre-wrap break-all bg-muted/50 rounded-lg p-4">{previewContent}</pre>
						</ScrollArea>
					{:else}
						<div class="flex items-center justify-center py-12">
							<AlertCircle class="h-5 w-5 text-muted-foreground mr-2" />
							<span class="text-sm text-muted-foreground">Unable to load file content</span>
						</div>
					{/if}
				</div>
			{:else if sortedEntries().length === 0}
				<div class="flex flex-col items-center justify-center py-12 text-center">
					<Folder class="mb-4 h-12 w-12 text-muted-foreground/50" />
					<h3 class="mb-2 text-lg font-semibold">Empty directory</h3>
					<p class="text-sm text-muted-foreground">
						This directory has no files or subdirectories.
					</p>
				</div>
			{:else}
				<ScrollArea class="h-full">
					<Table.Root>
						<Table.Header>
							<Table.Row>
								<Table.Head class="min-w-[250px]">Name</Table.Head>
								<Table.Head class="min-w-[80px]">Size</Table.Head>
								<Table.Head class="min-w-[120px]">Permissions</Table.Head>
								<Table.Head class="min-w-[120px]">Modified</Table.Head>
							</Table.Row>
						</Table.Header>
						<Table.Body>
							{#each sortedEntries() as entry (entry.name)}
								<Table.Row
									class="cursor-pointer hover:bg-muted/50 transition-colors"
									onclick={() => handleEntryClick(entry)}
								>
									<Table.Cell>
										<div class="flex items-center gap-2">
											{#if entry.is_dir}
												<Folder class="h-4 w-4 text-blue-500 flex-shrink-0" />
											{:else}
												<File class="h-4 w-4 text-muted-foreground flex-shrink-0" />
											{/if}
											<span class="font-mono text-sm truncate" title={entry.name}>
												{entry.name}
											</span>
											{#if entry.is_dir}
												<Badge variant="outline" class="text-xs px-1.5 py-0">dir</Badge>
											{/if}
										</div>
									</Table.Cell>
									<Table.Cell class="font-mono text-sm text-muted-foreground">
										{entry.is_dir ? "-" : formatSize(entry.size)}
									</Table.Cell>
									<Table.Cell class="font-mono text-xs text-muted-foreground">
										{entry.permissions}
									</Table.Cell>
									<Table.Cell class="text-sm text-muted-foreground">
										{entry.modified}
									</Table.Cell>
								</Table.Row>
							{/each}
						</Table.Body>
					</Table.Root>
				</ScrollArea>
			{/if}
		</div>
	</Sheet.Content>
</Sheet.Root>
