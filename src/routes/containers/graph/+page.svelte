<script lang="ts">
import { goto } from "$app/navigation";
import DependencyGraph from "$lib/components/containers/DependencyGraph.svelte";
import * as Alert from "$lib/components/ui/alert";
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import * as Card from "$lib/components/ui/card";
import { Skeleton } from "$lib/components/ui/skeleton";
import { containersStore } from "$lib/stores/containers.svelte";
import { networksStore } from "$lib/stores/networks.svelte";
import type { Container } from "$lib/types/container";
import type { Network } from "$lib/types/network";
import { AlertCircle, ArrowLeft, GitBranch, RefreshCw } from "lucide-svelte";
import { onDestroy, onMount } from "svelte";

let isLoading = $state(true);
let error = $state<string | null>(null);
let containers = $state<Container[]>([]);
let networks = $state<Network[]>([]);

async function loadData() {
	try {
		isLoading = true;
		error = null;

		await Promise.all([
			containersStore.loadContainers(true),
			networksStore.loadNetworks(),
		]);

		containers = containersStore.containers;
		networks = networksStore.networks;
	} catch (err: any) {
		console.error("Failed to load graph data:", err);
		error = err.message || "Failed to load containers and networks";
	} finally {
		isLoading = false;
	}
}

onMount(() => {
	loadData();
});
</script>

<div class="space-y-6">
	<!-- Header -->
	<div class="flex items-center justify-between">
		<div class="flex items-center gap-4">
			<Button variant="outline" size="sm" onclick={() => goto("/containers")}>
				<ArrowLeft class="mr-2 h-4 w-4" />
				Back
			</Button>
			<div>
				<h1 class="text-2xl font-bold flex items-center gap-2">
					<GitBranch class="h-6 w-6" />
					Container Dependency Graph
				</h1>
				<p class="text-sm text-muted-foreground mt-1">
					Visualize how containers are connected through shared networks
				</p>
			</div>
		</div>

		<div class="flex items-center gap-2">
			<Badge variant="secondary">
				{containers.length} containers
			</Badge>
			<Badge variant="secondary">
				{networks.length} networks
			</Badge>
			<Button
				variant="outline"
				size="sm"
				onclick={loadData}
				disabled={isLoading}
			>
				<RefreshCw class="mr-2 h-4 w-4 {isLoading ? 'animate-spin' : ''}" />
				Refresh
			</Button>
		</div>
	</div>

	<!-- Error -->
	{#if error}
		<Alert.Root variant="destructive">
			<AlertCircle class="h-4 w-4" />
			<Alert.Title>Error</Alert.Title>
			<Alert.Description>{error}</Alert.Description>
		</Alert.Root>
	{/if}

	<!-- Graph -->
	<Card.Root class="overflow-hidden">
		<Card.Content class="p-0">
			{#if isLoading}
				<div class="flex items-center justify-center h-[600px]">
					<div class="text-center space-y-4">
						<Skeleton class="h-8 w-48 mx-auto rounded" />
						<Skeleton class="h-4 w-32 mx-auto rounded" />
					</div>
				</div>
			{:else if containers.length === 0}
				<div class="flex flex-col items-center justify-center h-[600px] text-center">
					<GitBranch class="mb-4 h-12 w-12 text-muted-foreground/40" />
					<h3 class="mb-2 text-lg font-semibold">No containers found</h3>
					<p class="text-sm text-muted-foreground max-w-md">
						Start some containers to see their dependency graph here.
					</p>
					<Button
						variant="outline"
						size="sm"
						class="mt-4"
						onclick={() => goto("/containers")}
					>
						Go to Containers
					</Button>
				</div>
			{:else}
				<div class="h-[600px]">
					<DependencyGraph {containers} {networks} />
				</div>
			{/if}
		</Card.Content>
	</Card.Root>
</div>
