<script lang="ts">
import {
	Search,
	Copy,
	ClipboardCopy,
	Settings,
	AlertCircle,
	Variable,
	RefreshCw,
	Info,
} from "lucide-svelte";

import { Button } from "$lib/components/ui/button";
import { Badge } from "$lib/components/ui/badge";
import * as Card from "$lib/components/ui/card";
import * as Sheet from "$lib/components/ui/sheet";
import { Input } from "$lib/components/ui/input";
import { ScrollArea } from "$lib/components/ui/scroll-area";
import * as Alert from "$lib/components/ui/alert";
import * as Table from "$lib/components/ui/table";
import { Skeleton } from "$lib/components/ui/skeleton";

import { getContainerDetails } from "$lib/services/tauri-commands";
import type { ContainerInspect as ContainerInspectType } from "$lib/types/container";
import { toast } from "svelte-sonner";

interface Props {
	containerId: string;
	containerName: string;
	open: boolean;
	onOpenChange: (open: boolean) => void;
}

const { containerId, containerName, open, onOpenChange }: Props = $props();

let inspectData: ContainerInspectType | null = $state(null);
let isLoading = $state(false);
let error = $state<string | null>(null);
let envSearchTerm = $state("");

// docker gives env as "KEY=value" strings, split them into key/value
interface EnvVar {
	key: string;
	value: string;
	raw: string;
}

const parsedEnvVars = $derived.by<EnvVar[]>(() => {
	if (!inspectData?.config?.env) return [];

	return inspectData.config.env.map((entry: string) => {
		const eqIndex = entry.indexOf("=");
		if (eqIndex === -1) {
			return { key: entry, value: "", raw: entry };
		}
		return {
			key: entry.substring(0, eqIndex),
			value: entry.substring(eqIndex + 1),
			raw: entry,
		};
	});
});

const filteredEnvVars = $derived.by<EnvVar[]>(() => {
	const vars = parsedEnvVars;
	if (!envSearchTerm.trim()) return vars;

	const term = envSearchTerm.toLowerCase();
	return vars.filter(
		(v: EnvVar) =>
			v.key.toLowerCase().includes(term) ||
			v.value.toLowerCase().includes(term),
	);
});

async function loadInspectData() {
	if (isLoading) return;

	try {
		isLoading = true;
		error = null;
		inspectData = await getContainerDetails(containerId);
	} catch (err: any) {
		console.error("Failed to load container inspect data:", err);
		error = err.message || "Failed to load container details";
		toast.error("Failed to load container details");
	} finally {
		isLoading = false;
	}
}

async function copyEnvVar(envVar: EnvVar) {
	try {
		await navigator.clipboard.writeText(`${envVar.key}=${envVar.value}`);
		toast.success("Copied!");
	} catch {
		toast.error("Failed to copy to clipboard");
	}
}

// copies whatever is currently visible after the search filter
async function copyAllEnvVars() {
	const vars = filteredEnvVars;
	if (vars.length === 0) {
		toast.info("No environment variables to copy");
		return;
	}

	try {
		const text = vars.map((v: EnvVar) => `${v.key}=${v.value}`).join("\n");
		await navigator.clipboard.writeText(text);
		toast.success(`Copied ${vars.length} environment variable${vars.length !== 1 ? "s" : ""}!`);
	} catch {
		toast.error("Failed to copy to clipboard");
	}
}

$effect(() => {
	if (open && containerId) {
		loadInspectData();
	}
});
</script>

<Sheet.Root {open} {onOpenChange}>
	<Sheet.Content side="right" class="w-full sm:max-w-3xl flex flex-col">
		<Sheet.Header class="space-y-4 flex-shrink-0">
			<div class="flex items-center justify-between">
				<div class="space-y-1">
					<Sheet.Title class="flex items-center gap-2">
						<Settings class="h-5 w-5" />
						Container Inspect
					</Sheet.Title>
					<Sheet.Description>
						Details for <span class="font-mono font-medium">{containerName}</span>
					</Sheet.Description>
				</div>

				<Button
					variant="outline"
					size="sm"
					onclick={() => loadInspectData()}
					disabled={isLoading}
				>
					<RefreshCw class="mr-2 h-4 w-4 {isLoading ? 'animate-spin' : ''}" />
					Refresh
				</Button>
			</div>
		</Sheet.Header>

		{#if error}
			<Alert.Root variant="destructive" class="my-4 flex-shrink-0">
				<AlertCircle class="h-4 w-4" />
				<Alert.Title>Error</Alert.Title>
				<Alert.Description>{error}</Alert.Description>
			</Alert.Root>
		{/if}

		<div class="flex-1 min-h-0">
			<ScrollArea class="h-full">
				<div class="space-y-6 p-1">
					{#if isLoading && !inspectData}
						<Card.Root>
							<Card.Header>
								<Skeleton class="h-6 w-48 rounded" />
							</Card.Header>
							<Card.Content class="space-y-3">
								{#each Array(5) as _}
									<div class="flex items-center gap-4">
										<Skeleton class="h-4 w-32 rounded" />
										<Skeleton class="h-4 w-64 rounded" />
									</div>
								{/each}
							</Card.Content>
						</Card.Root>
					{:else if !inspectData}
						<div class="flex flex-col items-center justify-center h-64 text-center">
							<Info class="mb-4 h-12 w-12 text-muted-foreground/50" />
							<h3 class="mb-2 text-lg font-semibold">No data available</h3>
							<p class="text-sm text-muted-foreground max-w-md">
								Unable to retrieve inspect data for this container.
							</p>
						</div>
					{:else}
						<Card.Root>
							<Card.Header>
								<Card.Title class="flex items-center gap-2">
									<Info class="h-5 w-5" />
									General
								</Card.Title>
							</Card.Header>
							<Card.Content>
								<div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-sm">
									<div class="space-y-1">
										<div class="text-muted-foreground">ID</div>
										<div class="font-mono truncate" title={inspectData.id}>{inspectData.id.substring(0, 24)}</div>
									</div>
									<div class="space-y-1">
										<div class="text-muted-foreground">Image</div>
										<div class="font-mono truncate" title={inspectData.config.image}>{inspectData.config.image}</div>
									</div>
									<div class="space-y-1">
										<div class="text-muted-foreground">Created</div>
										<div class="font-mono">{new Date(inspectData.created).toLocaleString()}</div>
									</div>
									<div class="space-y-1">
										<div class="text-muted-foreground">Status</div>
										<Badge variant={inspectData.state.running ? "default" : "secondary"}>
											{inspectData.state.status}
										</Badge>
									</div>
									<div class="space-y-1">
										<div class="text-muted-foreground">Hostname</div>
										<div class="font-mono">{inspectData.config.hostname}</div>
									</div>
									<div class="space-y-1">
										<div class="text-muted-foreground">Working Dir</div>
										<div class="font-mono">{inspectData.config.working_dir || "/"}</div>
									</div>
									{#if inspectData.config.cmd && inspectData.config.cmd.length > 0}
										<div class="space-y-1 md:col-span-2">
											<div class="text-muted-foreground">Command</div>
											<div class="font-mono text-xs bg-muted/50 rounded p-2 truncate" title={inspectData.config.cmd.join(" ")}>
												{inspectData.config.cmd.join(" ")}
											</div>
										</div>
									{/if}
								</div>
							</Card.Content>
						</Card.Root>

						<Card.Root>
							<Card.Header>
								<div class="flex items-center justify-between">
									<Card.Title class="flex items-center gap-2">
										<Variable class="h-5 w-5" />
										Environment Variables
										<Badge variant="secondary" class="ml-1">
											{filteredEnvVars.length}{#if envSearchTerm.trim()} / {parsedEnvVars.length}{/if}
										</Badge>
									</Card.Title>
									<Button
										variant="outline"
										size="sm"
										onclick={copyAllEnvVars}
										disabled={filteredEnvVars.length === 0}
									>
										<ClipboardCopy class="mr-2 h-4 w-4" />
										Copy All
									</Button>
								</div>
								<div class="relative mt-2">
									<Search class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
									<Input
										placeholder="Search environment variables..."
										bind:value={envSearchTerm}
										class="pl-10"
									/>
								</div>
							</Card.Header>
							<Card.Content class="p-0">
								{#if parsedEnvVars.length === 0}
									<div class="flex flex-col items-center justify-center py-8 text-center">
										<Variable class="mb-2 h-8 w-8 text-muted-foreground/50" />
										<p class="text-sm text-muted-foreground">No environment variables defined</p>
									</div>
								{:else if filteredEnvVars.length === 0}
									<div class="flex flex-col items-center justify-center py-8 text-center">
										<Search class="mb-2 h-8 w-8 text-muted-foreground/50" />
										<p class="text-sm text-muted-foreground">No variables match "{envSearchTerm}"</p>
										<Button
											variant="link"
											size="sm"
											class="mt-1"
											onclick={() => (envSearchTerm = "")}
										>
											Clear search
										</Button>
									</div>
								{:else}
									<div class="overflow-x-auto">
										<Table.Root>
											<Table.Header>
												<Table.Row>
													<Table.Head class="min-w-[180px]">Key</Table.Head>
													<Table.Head class="min-w-[200px]">Value</Table.Head>
													<Table.Head class="w-[70px] text-right">Copy</Table.Head>
												</Table.Row>
											</Table.Header>
											<Table.Body>
												{#each filteredEnvVars as envVar (envVar.raw)}
													<Table.Row class="group hover:bg-muted/50">
														<Table.Cell class="font-mono text-sm font-medium align-top">
															<span class="break-all">{envVar.key}</span>
														</Table.Cell>
														<Table.Cell class="font-mono text-sm text-muted-foreground align-top">
															{#if envVar.value}
																<span class="break-all">{envVar.value}</span>
															{:else}
																<span class="italic text-muted-foreground/60">(empty)</span>
															{/if}
														</Table.Cell>
														<Table.Cell class="text-right align-top">
															<Button
																variant="ghost"
																size="icon"
																class="h-7 w-7 opacity-0 group-hover:opacity-100 transition-opacity"
																onclick={() => copyEnvVar(envVar)}
																title="Copy {envVar.key}"
															>
																<Copy class="h-3.5 w-3.5" />
																<span class="sr-only">Copy</span>
															</Button>
														</Table.Cell>
													</Table.Row>
												{/each}
											</Table.Body>
										</Table.Root>
									</div>
								{/if}
							</Card.Content>
						</Card.Root>

						{#if inspectData.config.labels && Object.keys(inspectData.config.labels).length > 0}
							<Card.Root>
								<Card.Header>
									<Card.Title class="flex items-center gap-2">
										<Settings class="h-5 w-5" />
										Labels
										<Badge variant="secondary" class="ml-1">
											{Object.keys(inspectData.config.labels).length}
										</Badge>
									</Card.Title>
								</Card.Header>
								<Card.Content class="p-0">
									<div class="overflow-x-auto">
										<Table.Root>
											<Table.Header>
												<Table.Row>
													<Table.Head class="min-w-[200px]">Key</Table.Head>
													<Table.Head>Value</Table.Head>
												</Table.Row>
											</Table.Header>
											<Table.Body>
												{#each Object.entries(inspectData.config.labels).sort(([a], [b]) => a.localeCompare(b)) as [key, value] (key)}
													<Table.Row class="hover:bg-muted/50">
														<Table.Cell class="font-mono text-sm font-medium align-top">
															<span class="break-all">{key}</span>
														</Table.Cell>
														<Table.Cell class="font-mono text-sm text-muted-foreground align-top">
															<span class="break-all">{value}</span>
														</Table.Cell>
													</Table.Row>
												{/each}
											</Table.Body>
										</Table.Root>
									</div>
								</Card.Content>
							</Card.Root>
						{/if}

						{#if inspectData.mounts && inspectData.mounts.length > 0}
							<Card.Root>
								<Card.Header>
									<Card.Title class="flex items-center gap-2">
										<Settings class="h-5 w-5" />
										Mounts
										<Badge variant="secondary" class="ml-1">
											{inspectData.mounts.length}
										</Badge>
									</Card.Title>
								</Card.Header>
								<Card.Content class="p-0">
									<div class="overflow-x-auto">
										<Table.Root>
											<Table.Header>
												<Table.Row>
													<Table.Head>Type</Table.Head>
													<Table.Head>Source</Table.Head>
													<Table.Head>Destination</Table.Head>
													<Table.Head>Mode</Table.Head>
												</Table.Row>
											</Table.Header>
											<Table.Body>
												{#each inspectData.mounts as mount}
													<Table.Row class="hover:bg-muted/50">
														<Table.Cell>
															<Badge variant="outline">{mount.type}</Badge>
														</Table.Cell>
														<Table.Cell class="font-mono text-sm">
															<span class="break-all">{mount.source}</span>
														</Table.Cell>
														<Table.Cell class="font-mono text-sm">
															<span class="break-all">{mount.destination}</span>
														</Table.Cell>
														<Table.Cell>
															<Badge variant={mount.rw ? "default" : "secondary"}>
																{mount.rw ? "rw" : "ro"}
															</Badge>
														</Table.Cell>
													</Table.Row>
												{/each}
											</Table.Body>
										</Table.Root>
									</div>
								</Card.Content>
							</Card.Root>
						{/if}
					{/if}
				</div>
			</ScrollArea>
		</div>
	</Sheet.Content>
</Sheet.Root>
