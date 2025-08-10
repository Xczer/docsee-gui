<script lang="ts">
	import { onDestroy } from "svelte";
	import {
		Terminal,
		Search,
		RefreshCw,
		Play,
		Pause,
		Copy,
		Download,
		ArrowDown,
		ScrollText,
		AlertCircle,
		Filter,
	} from "lucide-svelte";
	import { invoke } from "@tauri-apps/api/core";
	import { Button } from "$lib/components/ui/button";
	import { Badge } from "$lib/components/ui/badge";
	import * as Card from "$lib/components/ui/card";
	import * as Sheet from "$lib/components/ui/sheet";
	import { Input } from "$lib/components/ui/input";
	import { Checkbox } from "$lib/components/ui/checkbox";
	import { Label } from "$lib/components/ui/label";
	import { ScrollArea } from "$lib/components/ui/scroll-area";
	import * as Alert from "$lib/components/ui/alert";
	import { Skeleton } from "$lib/components/ui/skeleton";
	import { toast } from "svelte-sonner";

	interface Props {
		projectName: string;
		open: boolean;
		onOpenChange: (open: boolean) => void;
	}

	const { projectName, open, onOpenChange }: Props = $props();

	interface ComposeLogLine {
		service: string;
		timestamp?: string;
		content: string;
	}

	let logs: ComposeLogLine[] = $state([]);
	let isLoading = $state(false);
	let error = $state<string | null>(null);
	let autoRefresh = $state(false);
	let autoRefreshInterval: ReturnType<typeof setInterval> | null = null;
	let searchTerm = $state("");
	let autoScrollEnabled = $state(true);
	let scrollViewport = $state<HTMLElement | null>(null);

	let allServices = $state<string[]>([]);
	let enabledServices = $state<Set<string>>(new Set());

	// one colour per service so each is easy to spot in the mixed stream
	const SERVICE_COLORS = [
		"text-blue-500",
		"text-green-500",
		"text-purple-500",
		"text-orange-500",
		"text-pink-500",
		"text-cyan-500",
		"text-yellow-500",
		"text-red-400",
		"text-indigo-500",
		"text-emerald-500",
		"text-rose-500",
		"text-teal-500",
	];

	const SERVICE_BG_COLORS = [
		"bg-blue-500/10 border-blue-500/30",
		"bg-green-500/10 border-green-500/30",
		"bg-purple-500/10 border-purple-500/30",
		"bg-orange-500/10 border-orange-500/30",
		"bg-pink-500/10 border-pink-500/30",
		"bg-cyan-500/10 border-cyan-500/30",
		"bg-yellow-500/10 border-yellow-500/30",
		"bg-red-400/10 border-red-400/30",
		"bg-indigo-500/10 border-indigo-500/30",
		"bg-emerald-500/10 border-emerald-500/30",
		"bg-rose-500/10 border-rose-500/30",
		"bg-teal-500/10 border-teal-500/30",
	];

	function getServiceColor(service: string): string {
		const index = allServices.indexOf(service);
		return SERVICE_COLORS[index % SERVICE_COLORS.length];
	}

	function getServiceBgColor(service: string): string {
		const index = allServices.indexOf(service);
		return SERVICE_BG_COLORS[index % SERVICE_BG_COLORS.length];
	}

	// compose spits everything into one text blob, split it back per service
	function parseComposeLogs(rawOutput: string): ComposeLogLine[] {
		const lines: ComposeLogLine[] = [];
		if (!rawOutput) return lines;

		for (const line of rawOutput.split("\n")) {
			if (!line.trim()) continue;

			// lines look like "service | content", sometimes with a timestamp after the pipe
			const pipeIndex = line.indexOf("|");
			if (pipeIndex > 0) {
				const service = line.slice(0, pipeIndex).trim();
				let content = line.slice(pipeIndex + 1).trim();
				let timestamp: string | undefined;

				const tsMatch = content.match(
					/^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}[\.\d]*Z?)\s*/,
				);
				if (tsMatch) {
					timestamp = tsMatch[1];
					content = content.slice(tsMatch[0].length);
				}

				lines.push({ service, timestamp, content });
			} else {
				// no pipe means its not tagged to a service, dump under system
				lines.push({ service: "system", content: line.trim() });
			}
		}

		return lines;
	}

	async function loadLogs(isRefresh = false) {
		if (isLoading && !isRefresh) return;

		try {
			isLoading = true;
			error = null;

			const rawOutput: string = await invoke("compose_logs_cmd", {
				projectName,
				tail: "200",
			});

			logs = parseComposeLogs(rawOutput);

			const services = [...new Set(logs.map((l) => l.service))].sort();
			const newServices = services.filter((s) => !allServices.includes(s));

			if (newServices.length > 0 || allServices.length === 0) {
				allServices = services;
				enabledServices = new Set(services);
			}

			if (autoScrollEnabled) {
				scrollToBottom();
			}
		} catch (err: any) {
			console.error("Failed to load compose logs:", err);
			error =
				typeof err === "string"
					? err
					: err.message || "Failed to load compose logs";
		} finally {
			isLoading = false;
		}
	}

	const filteredLogs = $derived(() => {
		let filtered = logs;

		if (enabledServices.size < allServices.length) {
			filtered = filtered.filter((l) => enabledServices.has(l.service));
		}

		if (searchTerm.trim()) {
			const term = searchTerm.toLowerCase();
			filtered = filtered.filter(
				(l) =>
					l.content.toLowerCase().includes(term) ||
					l.service.toLowerCase().includes(term),
			);
		}

		return filtered;
	});

	function toggleService(service: string) {
		const newSet = new Set(enabledServices);
		if (newSet.has(service)) {
			newSet.delete(service);
		} else {
			newSet.add(service);
		}
		enabledServices = newSet;
	}

	function selectAllServices() {
		enabledServices = new Set(allServices);
	}

	function deselectAllServices() {
		enabledServices = new Set();
	}

	function startAutoRefresh() {
		stopAutoRefresh();
		if (autoRefresh) {
			autoRefreshInterval = setInterval(() => {
				loadLogs(true);
			}, 3000);
		}
	}

	function stopAutoRefresh() {
		if (autoRefreshInterval) {
			clearInterval(autoRefreshInterval);
			autoRefreshInterval = null;
		}
	}

	function toggleAutoRefresh() {
		autoRefresh = !autoRefresh;
		if (autoRefresh) {
			startAutoRefresh();
		} else {
			stopAutoRefresh();
		}
	}

	function scrollToBottom() {
		const el = scrollViewport;
		if (!el) return;
		// wait a tick so the new rows are actually in the dom before scrolling
		setTimeout(() => {
			el.scrollTop = el.scrollHeight;
		}, 50);
	}

	async function copyLogs() {
		try {
			const text = filteredLogs()
				.map((l) => {
					const ts = l.timestamp ? `[${l.timestamp}] ` : "";
					return `${ts}[${l.service}] ${l.content}`;
				})
				.join("\n");
			await navigator.clipboard.writeText(text);
			toast.success("Logs copied to clipboard");
		} catch {
			toast.error("Failed to copy logs");
		}
	}

	function exportLogs() {
		try {
			const text = filteredLogs()
				.map((l) => {
					const ts = l.timestamp ? `[${l.timestamp}] ` : "";
					return `${ts}[${l.service}] ${l.content}`;
				})
				.join("\n");

			const blob = new Blob([text], { type: "text/plain" });
			const url = URL.createObjectURL(blob);
			const a = document.createElement("a");
			a.href = url;
			a.download = `${projectName}_compose_logs_${new Date().toISOString().split("T")[0]}.log`;
			document.body.appendChild(a);
			a.click();
			document.body.removeChild(a);
			URL.revokeObjectURL(url);
			toast.success("Logs exported");
		} catch {
			toast.error("Failed to export logs");
		}
	}

	function formatTimestamp(timestamp?: string): string {
		if (!timestamp) return "";
		try {
			const date = new Date(timestamp);
			return date.toLocaleTimeString("en-US", {
				hour12: false,
				hour: "2-digit",
				minute: "2-digit",
				second: "2-digit",
			});
		} catch {
			return timestamp;
		}
	}

	$effect(() => {
		if (open && projectName) {
			loadLogs();
		}
	});

	$effect(() => {
		if (autoRefresh && open) {
			startAutoRefresh();
		} else {
			stopAutoRefresh();
		}
	});

	onDestroy(() => {
		stopAutoRefresh();
	});
</script>

<Sheet.Root {open} {onOpenChange}>
	<Sheet.Content side="right" class="w-full sm:max-w-4xl flex flex-col">
		<Sheet.Header class="space-y-4 flex-shrink-0">
			<div class="flex items-center justify-between">
				<div class="space-y-1">
					<Sheet.Title class="flex items-center gap-2">
						<Terminal class="h-5 w-5" />
						Compose Logs
					</Sheet.Title>
					<Sheet.Description>
						Logs for project
						<span class="font-mono font-medium">{projectName}</span>
					</Sheet.Description>
				</div>

				<div class="flex items-center gap-2">
					<Button
						variant="outline"
						size="sm"
						onclick={() => loadLogs(true)}
						disabled={isLoading}
					>
						<RefreshCw
							class="mr-2 h-4 w-4 {isLoading ? 'animate-spin' : ''}"
						/>
						Refresh
					</Button>
					<Button
						variant={autoRefresh ? "default" : "outline"}
						size="sm"
						onclick={toggleAutoRefresh}
					>
						{#if autoRefresh}
							<Pause class="mr-2 h-4 w-4" />
							Stop Auto
						{:else}
							<Play class="mr-2 h-4 w-4" />
							Auto Refresh
						{/if}
					</Button>
				</div>
			</div>

			<Card.Root>
				<Card.Content class="p-4 space-y-4">
					<div class="relative">
						<Search
							class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground"
						/>
						<Input
							placeholder="Search logs..."
							bind:value={searchTerm}
							class="pl-10"
						/>
					</div>

					{#if allServices.length > 0}
						<div class="space-y-2">
							<div class="flex items-center justify-between">
								<div class="flex items-center gap-2">
									<Filter class="h-4 w-4 text-muted-foreground" />
									<span class="text-sm font-medium">Services</span>
								</div>
								<div class="flex items-center gap-2">
									<Button
										variant="ghost"
										size="sm"
										class="h-6 text-xs"
										onclick={selectAllServices}
									>
										All
									</Button>
									<Button
										variant="ghost"
										size="sm"
										class="h-6 text-xs"
										onclick={deselectAllServices}
									>
										None
									</Button>
								</div>
							</div>
							<div class="flex flex-wrap gap-2">
								{#each allServices as service (service)}
									<button
										class="inline-flex items-center gap-1.5 px-2 py-1 rounded-md border text-xs font-medium transition-colors {enabledServices.has(
											service,
										)
											? getServiceBgColor(service)
											: 'bg-muted/30 border-border text-muted-foreground opacity-50'}"
										onclick={() => toggleService(service)}
									>
										<span
											class="h-2 w-2 rounded-full {enabledServices.has(
												service,
											)
												? getServiceColor(service).replace('text-', 'bg-')
												: 'bg-muted-foreground'}"
										></span>
										{service}
									</button>
								{/each}
							</div>
						</div>
					{/if}

					<div class="flex items-center justify-between pt-2 border-t">
						<div class="flex items-center gap-2">
							<Button
								variant="outline"
								size="sm"
								onclick={copyLogs}
								disabled={filteredLogs().length === 0}
							>
								<Copy class="mr-2 h-4 w-4" />
								Copy
							</Button>
							<Button
								variant="outline"
								size="sm"
								onclick={exportLogs}
								disabled={filteredLogs().length === 0}
							>
								<Download class="mr-2 h-4 w-4" />
								Export
							</Button>
						</div>
						<div class="text-sm text-muted-foreground">
							{filteredLogs().length} of {logs.length} entries
						</div>
					</div>
				</Card.Content>
			</Card.Root>
		</Sheet.Header>

		{#if error}
			<Alert.Root variant="destructive" class="my-4 flex-shrink-0">
				<AlertCircle class="h-4 w-4" />
				<Alert.Title>Error</Alert.Title>
				<Alert.Description>{error}</Alert.Description>
			</Alert.Root>
		{/if}

		<div class="flex-1 mt-4 min-h-0">
			<Card.Root class="h-full flex flex-col">
				<Card.Header class="pb-3 flex-shrink-0">
					<div class="flex items-center justify-between">
						<Card.Title class="text-base">Logs</Card.Title>
						<div class="flex items-center gap-2">
							{#if autoRefresh}
								<Badge variant="default" class="gap-1">
									<span
										class="h-2 w-2 rounded-full bg-green-500 animate-pulse"
									></span>
									Auto Refresh
								</Badge>
							{/if}
							<Button
								variant="outline"
								size="sm"
								onclick={() => {
									autoScrollEnabled = !autoScrollEnabled;
									if (autoScrollEnabled) scrollToBottom();
								}}
								class="gap-1"
							>
								<ArrowDown class="h-3 w-3" />
								{autoScrollEnabled ? "Auto-scroll ON" : "Auto-scroll OFF"}
							</Button>
						</div>
					</div>
				</Card.Header>

				<Card.Content class="p-0 flex-1 flex flex-col min-h-0">
					{#if isLoading && logs.length === 0}
						<div class="p-6 space-y-3">
							{#each Array(10) as _}
								<div class="flex items-start space-x-3">
									<Skeleton class="h-4 w-16 rounded" />
									<Skeleton class="h-4 w-12 rounded" />
									<Skeleton class="h-4 flex-1 rounded" />
								</div>
							{/each}
						</div>
					{:else if filteredLogs().length === 0}
						<div
							class="flex flex-col items-center justify-center h-64 text-center"
						>
							<ScrollText
								class="mb-4 h-12 w-12 text-muted-foreground/50"
							/>
							<h3 class="mb-2 text-lg font-semibold">No logs found</h3>
							<p class="text-sm text-muted-foreground max-w-md">
								{logs.length === 0
									? "This compose project has no logs available."
									: "No logs match your current filters."}
							</p>
						</div>
					{:else}
						<div class="flex-1 min-h-0">
							<ScrollArea class="h-full">
								<div
									bind:this={scrollViewport}
									class="p-4 font-mono text-xs space-y-0.5"
								>
									{#each filteredLogs() as log, index (index)}
										<div
											class="flex items-start gap-2 group hover:bg-muted/50 px-2 py-0.5 rounded min-h-5"
										>
											{#if log.timestamp}
												<span
													class="text-muted-foreground shrink-0 mt-px w-16"
												>
													{formatTimestamp(log.timestamp)}
												</span>
											{/if}

											<span
												class="shrink-0 mt-px px-1.5 py-0 rounded text-[10px] font-semibold border {getServiceBgColor(
													log.service,
												)} {getServiceColor(log.service)}"
											>
												{log.service}
											</span>

											<span
												class="flex-1 break-all whitespace-pre-wrap leading-relaxed"
											>
												{log.content}
											</span>
										</div>
									{/each}
								</div>
							</ScrollArea>
						</div>
					{/if}
				</Card.Content>
			</Card.Root>
		</div>
	</Sheet.Content>
</Sheet.Root>
