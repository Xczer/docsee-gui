<script lang="ts">
import {
	AlertCircle,
	GitCompare,
	Layers,
	Loader2,
} from "lucide-svelte";

import * as Alert from "$lib/components/ui/alert";
import { Badge } from "$lib/components/ui/badge";
import * as Card from "$lib/components/ui/card";
import * as Dialog from "$lib/components/ui/dialog";
import { Separator } from "$lib/components/ui/separator";

import { getImageHistory, handleTauriError } from "$lib/services/tauri-commands";
import type { ImageHistoryEntry } from "$lib/types/image";

interface Props {
	open: boolean;
	onOpenChange: (open: boolean) => void;
	imageId1: string;
	imageName1: string;
	imageId2: string;
	imageName2: string;
}

let {
	open = $bindable(),
	onOpenChange,
	imageId1,
	imageName1,
	imageId2,
	imageName2,
}: Props = $props();

let isLoading = $state(true);
let error = $state<string | null>(null);
let history1 = $state<ImageHistoryEntry[]>([]);
let history2 = $state<ImageHistoryEntry[]>([]);

// layers present in both images (ignore <missing> ones)
const sharedLayerIds = $derived(() => {
	const ids1 = new Set(history1.map((h) => h.id).filter((id) => id && id !== "<missing>"));
	const ids2 = new Set(history2.map((h) => h.id).filter((id) => id && id !== "<missing>"));
	const shared = new Set<string>();
	for (const id of ids1) {
		if (ids2.has(id)) {
			shared.add(id);
		}
	}
	return shared;
});

const summary = $derived(() => {
	const shared = sharedLayerIds();
	const unique1 = history1.filter(
		(h) => !h.id || h.id === "<missing>" || !shared.has(h.id),
	).length;
	const unique2 = history2.filter(
		(h) => !h.id || h.id === "<missing>" || !shared.has(h.id),
	).length;
	return {
		shared: shared.size,
		uniqueToImage1: unique1,
		uniqueToImage2: unique2,
	};
});

function isSharedLayer(entry: ImageHistoryEntry): boolean {
	return !!entry.id && entry.id !== "<missing>" && sharedLayerIds().has(entry.id);
}

function formatSize(bytes: number): string {
	if (bytes === 0) return "0 B";
	const units = ["B", "KB", "MB", "GB", "TB"];
	let size = Math.abs(bytes);
	let unitIndex = 0;
	while (size >= 1024 && unitIndex < units.length - 1) {
		size /= 1024;
		unitIndex++;
	}
	return `${unitIndex === 0 ? size : size.toFixed(1)} ${units[unitIndex]}`;
}

function formatDate(timestamp: number): string {
	if (timestamp === 0) return "N/A";
	return new Date(timestamp * 1000).toLocaleDateString(undefined, {
		year: "numeric",
		month: "short",
		day: "numeric",
	});
}

function truncateCommand(cmd: string): string {
	// clean up the noisy /bin/sh -c #(nop) junk docker adds
	const cleaned = cmd
		.replace(/^\/bin\/sh -c #\(nop\)\s+/, "")
		.replace(/^\/bin\/sh -c\s+/, "RUN ")
		.replace(/^\|?\d+\s+/, "");
	if (cleaned.length > 120) {
		return cleaned.substring(0, 117) + "...";
	}
	return cleaned;
}

async function loadHistories() {
	isLoading = true;
	error = null;
	try {
		const [h1, h2] = await Promise.all([
			getImageHistory(imageId1),
			getImageHistory(imageId2),
		]);
		history1 = h1;
		history2 = h2;
	} catch (err) {
		error = handleTauriError(err);
	} finally {
		isLoading = false;
	}
}

$effect(() => {
	if (open && imageId1 && imageId2) {
		loadHistories();
	}
});
</script>

<Dialog.Root
	bind:open
	onOpenChange={(value) => {
		open = value;
		onOpenChange(value);
	}}
>
	<Dialog.Content class="max-w-4xl max-h-[85vh] overflow-hidden flex flex-col">
		<Dialog.Header>
			<Dialog.Title class="flex items-center gap-2">
				<GitCompare class="h-5 w-5" />
				Image Comparison
			</Dialog.Title>
			<Dialog.Description>
				Comparing layers between two images to identify shared and unique layers.
			</Dialog.Description>
		</Dialog.Header>

		{#if isLoading}
			<div class="flex flex-col items-center justify-center py-12 gap-3">
				<Loader2 class="h-8 w-8 animate-spin text-muted-foreground" />
				<p class="text-sm text-muted-foreground">Loading image histories...</p>
			</div>
		{:else if error}
			<Alert.Root variant="destructive">
				<AlertCircle class="h-4 w-4" />
				<Alert.Title>Error</Alert.Title>
				<Alert.Description>{error}</Alert.Description>
			</Alert.Root>
		{:else}
			<!-- Summary -->
			<div class="flex flex-wrap items-center gap-3 pb-2">
				<Badge variant="outline" class="gap-1.5 bg-green-50 border-green-300 text-green-700 dark:bg-green-950 dark:border-green-800 dark:text-green-400">
					<Layers class="h-3 w-3" />
					{summary().shared} shared layer{summary().shared !== 1 ? "s" : ""}
				</Badge>
				<Badge variant="outline" class="gap-1.5 bg-orange-50 border-orange-300 text-orange-700 dark:bg-orange-950 dark:border-orange-800 dark:text-orange-400">
					{summary().uniqueToImage1} unique to {imageName1}
				</Badge>
				<Badge variant="outline" class="gap-1.5 bg-amber-50 border-amber-300 text-amber-700 dark:bg-amber-950 dark:border-amber-800 dark:text-amber-400">
					{summary().uniqueToImage2} unique to {imageName2}
				</Badge>
			</div>

			<Separator />

			<!-- Side-by-side layer comparison -->
			<div class="grid grid-cols-2 gap-4 overflow-auto flex-1 min-h-0 pt-2">
				<!-- Image 1 Column -->
				<div class="flex flex-col min-h-0">
					<Card.Root class="flex flex-col min-h-0 h-full">
						<Card.Header class="pb-2 pt-3 px-3">
							<Card.Title class="text-sm font-semibold truncate" title={imageName1}>
								{imageName1}
							</Card.Title>
							<Card.Description class="text-xs">
								{history1.length} layer{history1.length !== 1 ? "s" : ""}
							</Card.Description>
						</Card.Header>
						<Card.Content class="p-0 overflow-auto flex-1">
							<div class="space-y-0">
								{#each history1 as layer, i}
									{@const shared = isSharedLayer(layer)}
									<div
										class="px-3 py-2 border-b last:border-b-0 text-xs {shared
											? 'bg-green-50 dark:bg-green-950/30'
											: 'bg-orange-50 dark:bg-orange-950/30'}"
									>
										<div class="flex items-center justify-between gap-2 mb-1">
											<Badge
												variant="outline"
												class="text-[10px] px-1.5 py-0 {shared
													? 'border-green-400 text-green-700 dark:text-green-400'
													: 'border-orange-400 text-orange-700 dark:text-orange-400'}"
											>
												{shared ? "Shared" : "Unique"}
											</Badge>
											<span class="text-muted-foreground font-mono">
												{formatSize(layer.size)}
											</span>
										</div>
										<div
											class="text-muted-foreground truncate font-mono"
											title={layer.created_by}
										>
											{truncateCommand(layer.created_by)}
										</div>
										<div class="text-muted-foreground/70 mt-0.5">
											{formatDate(layer.created)}
											{#if layer.id && layer.id !== "<missing>"}
												<span class="ml-2 font-mono">{layer.id.substring(7, 19)}</span>
											{/if}
										</div>
									</div>
								{/each}
								{#if history1.length === 0}
									<div class="px-3 py-6 text-center text-xs text-muted-foreground">
										No layers found
									</div>
								{/if}
							</div>
						</Card.Content>
					</Card.Root>
				</div>

				<!-- Image 2 Column -->
				<div class="flex flex-col min-h-0">
					<Card.Root class="flex flex-col min-h-0 h-full">
						<Card.Header class="pb-2 pt-3 px-3">
							<Card.Title class="text-sm font-semibold truncate" title={imageName2}>
								{imageName2}
							</Card.Title>
							<Card.Description class="text-xs">
								{history2.length} layer{history2.length !== 1 ? "s" : ""}
							</Card.Description>
						</Card.Header>
						<Card.Content class="p-0 overflow-auto flex-1">
							<div class="space-y-0">
								{#each history2 as layer, i}
									{@const shared = isSharedLayer(layer)}
									<div
										class="px-3 py-2 border-b last:border-b-0 text-xs {shared
											? 'bg-green-50 dark:bg-green-950/30'
											: 'bg-amber-50 dark:bg-amber-950/30'}"
									>
										<div class="flex items-center justify-between gap-2 mb-1">
											<Badge
												variant="outline"
												class="text-[10px] px-1.5 py-0 {shared
													? 'border-green-400 text-green-700 dark:text-green-400'
													: 'border-amber-400 text-amber-700 dark:text-amber-400'}"
											>
												{shared ? "Shared" : "Unique"}
											</Badge>
											<span class="text-muted-foreground font-mono">
												{formatSize(layer.size)}
											</span>
										</div>
										<div
											class="text-muted-foreground truncate font-mono"
											title={layer.created_by}
										>
											{truncateCommand(layer.created_by)}
										</div>
										<div class="text-muted-foreground/70 mt-0.5">
											{formatDate(layer.created)}
											{#if layer.id && layer.id !== "<missing>"}
												<span class="ml-2 font-mono">{layer.id.substring(7, 19)}</span>
											{/if}
										</div>
									</div>
								{/each}
								{#if history2.length === 0}
									<div class="px-3 py-6 text-center text-xs text-muted-foreground">
										No layers found
									</div>
								{/if}
							</div>
						</Card.Content>
					</Card.Root>
				</div>
			</div>
		{/if}
	</Dialog.Content>
</Dialog.Root>
