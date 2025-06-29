<script lang="ts">
	import { onDestroy } from "svelte";
	import {
		Network,
		RefreshCw,
		Play,
		Pause,
		Download,
		ArrowDownToLine,
		ArrowUpFromLine,
	} from "lucide-svelte";
	import { Button } from "$lib/components/ui/button";
	import { Badge } from "$lib/components/ui/badge";
	import * as Card from "$lib/components/ui/card";
	import * as Sheet from "$lib/components/ui/sheet";
	import { ScrollArea } from "$lib/components/ui/scroll-area";
	import { getContainerStats } from "$lib/services/tauri-commands";
	import type { ContainerStats } from "$lib/types/container";
	import { toast } from "svelte-sonner";

	interface Props {
		containerId: string;
		containerName?: string;
		open: boolean;
		onOpenChange: (open: boolean) => void;
	}

	const { containerId, containerName = "", open, onOpenChange }: Props = $props();

	let isLoading = $state(false);
	let autoRefresh = $state(false);
	let autoRefreshInterval: ReturnType<typeof setInterval> | null = null;

	// rolling window, only keep last 60 readings on the chart
	const MAX_POINTS = 60;
	let rxRateHistory: number[] = $state([]);
	let txRateHistory: number[] = $state([]);
	let timeLabels: string[] = $state([]);
	let lastRxBytes = $state(0);
	let lastTxBytes = $state(0);
	let totalRxBytes = $state(0);
	let totalTxBytes = $state(0);
	let currentRxRate = $state(0);
	let currentTxRate = $state(0);
	let peakRxRate = $state(0);
	let peakTxRate = $state(0);
	let hasInitialReading = $state(false);

	const CHART_WIDTH = 600;
	const CHART_HEIGHT = 200;
	const PADDING_LEFT = 70;
	const PADDING_RIGHT = 10;
	const PADDING_TOP = 10;
	const PADDING_BOTTOM = 30;
	const PLOT_WIDTH = CHART_WIDTH - PADDING_LEFT - PADDING_RIGHT;
	const PLOT_HEIGHT = CHART_HEIGHT - PADDING_TOP - PADDING_BOTTOM;

	function formatBytes(bytes: number): string {
		if (bytes === 0) return "0 B";
		const k = 1024;
		const sizes = ["B", "KB", "MB", "GB", "TB"];
		const i = Math.floor(Math.log(Math.abs(bytes)) / Math.log(k));
		return `${(bytes / k ** i).toFixed(1)} ${sizes[i]}`;
	}

	function formatRate(bytesPerSec: number): string {
		return `${formatBytes(bytesPerSec)}/s`;
	}

	function extractNetworkTotals(stats: ContainerStats): {
		rx: number;
		tx: number;
	} {
		if (!stats.networks) return { rx: 0, tx: 0 };
		let rx = 0;
		let tx = 0;
		for (const network of Object.values(stats.networks)) {
			rx += network.rx_bytes || 0;
			tx += network.tx_bytes || 0;
		}
		return { rx, tx };
	}

	async function fetchStats() {
		try {
			isLoading = true;
			const stats = await getContainerStats(containerId);
			const totals = extractNetworkTotals(stats);

			totalRxBytes = totals.rx;
			totalTxBytes = totals.tx;

			if (hasInitialReading) {
				// docker gives cumulative bytes, so diff over the ~2s tick = rate
				const rxDelta = Math.max(0, totals.rx - lastRxBytes);
				const txDelta = Math.max(0, totals.tx - lastTxBytes);
				currentRxRate = rxDelta / 2;
				currentTxRate = txDelta / 2;

				if (currentRxRate > peakRxRate) peakRxRate = currentRxRate;
				if (currentTxRate > peakTxRate) peakTxRate = currentTxRate;

				rxRateHistory = [
					...rxRateHistory.slice(-(MAX_POINTS - 1)),
					currentRxRate,
				];
				txRateHistory = [
					...txRateHistory.slice(-(MAX_POINTS - 1)),
					currentTxRate,
				];

				const now = new Date().toLocaleTimeString("en-US", {
					hour12: false,
					minute: "2-digit",
					second: "2-digit",
				});
				timeLabels = [...timeLabels.slice(-(MAX_POINTS - 1)), now];
			} else {
				hasInitialReading = true;
			}

			lastRxBytes = totals.rx;
			lastTxBytes = totals.tx;
		} catch (err: any) {
			console.error("Failed to fetch network stats:", err);
		} finally {
			isLoading = false;
		}
	}

	function startAutoRefresh() {
		stopAutoRefresh();
		if (autoRefresh) {
			autoRefreshInterval = setInterval(() => {
				fetchStats();
			}, 2000);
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

	// top of the y-axis, rounded to something clean
	const maxRate = $derived(() => {
		if (rxRateHistory.length === 0 && txRateHistory.length === 0) return 1024;
		const allRates = [...rxRateHistory, ...txRateHistory];
		const max = Math.max(...allRates);
		if (max < 1024) return Math.max(1024, Math.ceil(max / 512) * 512);
		if (max < 1024 * 1024)
			return Math.ceil(max / (1024 * 256)) * (1024 * 256);
		return Math.ceil(max / (1024 * 1024 * 10)) * (1024 * 1024 * 10);
	});

	function dataToX(index: number, total: number): number {
		if (total <= 1) return PADDING_LEFT;
		return PADDING_LEFT + (index / (total - 1)) * PLOT_WIDTH;
	}

	function dataToY(value: number, maxVal: number): number {
		if (maxVal === 0) return PADDING_TOP + PLOT_HEIGHT;
		const clamped = Math.min(value, maxVal);
		return PADDING_TOP + PLOT_HEIGHT - (clamped / maxVal) * PLOT_HEIGHT;
	}

	function generatePolylinePoints(
		data: number[],
		maxVal: number,
	): string {
		if (data.length < 2) return "";
		return data
			.map(
				(value, i) =>
					`${dataToX(i, data.length)},${dataToY(value, maxVal)}`,
			)
			.join(" ");
	}

	function generateAreaPoints(data: number[], maxVal: number): string {
		if (data.length < 2) return "";
		const linePoints = data.map(
			(value, i) =>
				`${dataToX(i, data.length)},${dataToY(value, maxVal)}`,
		);
		const bottomRight = `${dataToX(data.length - 1, data.length)},${PADDING_TOP + PLOT_HEIGHT}`;
		const bottomLeft = `${PADDING_LEFT},${PADDING_TOP + PLOT_HEIGHT}`;
		return `${bottomLeft} ${linePoints.join(" ")} ${bottomRight}`;
	}

	function getYGridValues(maxVal: number): number[] {
		return [0, 0.25, 0.5, 0.75, 1].map((f) => f * maxVal);
	}

	function resetData() {
		rxRateHistory = [];
		txRateHistory = [];
		timeLabels = [];
		lastRxBytes = 0;
		lastTxBytes = 0;
		totalRxBytes = 0;
		totalTxBytes = 0;
		currentRxRate = 0;
		currentTxRate = 0;
		peakRxRate = 0;
		peakTxRate = 0;
		hasInitialReading = false;
	}

	// auto-start live mode on open, stop everything on close
	$effect(() => {
		if (open && containerId) {
			resetData();
			fetchStats();
			autoRefresh = true;
			startAutoRefresh();
		} else {
			stopAutoRefresh();
			autoRefresh = false;
		}
	});

	onDestroy(() => {
		stopAutoRefresh();
	});
</script>

<Sheet.Root {open} {onOpenChange}>
	<Sheet.Content side="right" class="w-full sm:max-w-3xl flex flex-col">
		<Sheet.Header class="flex-shrink-0">
			<div class="flex items-center justify-between">
				<div class="space-y-1">
					<Sheet.Title class="flex items-center gap-2">
						<Network class="h-5 w-5" />
						Network Traffic
					</Sheet.Title>
					<Sheet.Description>
						Real-time network I/O for
						<span class="font-mono font-medium">
							{containerName || containerId.slice(0, 12)}
						</span>
					</Sheet.Description>
				</div>

				<div class="flex items-center gap-2">
					<Button
						variant="outline"
						size="sm"
						onclick={() => fetchStats()}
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
							Stop
						{:else}
							<Play class="mr-2 h-4 w-4" />
							Live
						{/if}
					</Button>
				</div>
			</div>

			{#if autoRefresh}
				<Badge variant="default" class="gap-1 w-fit">
					<span
						class="h-2 w-2 rounded-full bg-green-500 animate-pulse"
					></span>
					Live (2s interval)
				</Badge>
			{/if}
		</Sheet.Header>

		<div class="flex-1 mt-6 min-h-0">
			<ScrollArea class="h-full">
				<div class="space-y-6 p-1">
					<!-- Summary Cards -->
					<div class="grid grid-cols-2 sm:grid-cols-4 gap-4">
						<Card.Root>
							<Card.Content class="p-4">
								<div class="flex items-center gap-2 mb-1">
									<ArrowDownToLine class="h-3 w-3 text-blue-500" />
									<span class="text-xs text-muted-foreground">RX Rate</span>
								</div>
								<div class="text-lg font-bold font-mono">
									{formatRate(currentRxRate)}
								</div>
							</Card.Content>
						</Card.Root>

						<Card.Root>
							<Card.Content class="p-4">
								<div class="flex items-center gap-2 mb-1">
									<ArrowUpFromLine class="h-3 w-3 text-green-500" />
									<span class="text-xs text-muted-foreground">TX Rate</span>
								</div>
								<div class="text-lg font-bold font-mono">
									{formatRate(currentTxRate)}
								</div>
							</Card.Content>
						</Card.Root>

						<Card.Root>
							<Card.Content class="p-4">
								<div class="flex items-center gap-2 mb-1">
									<ArrowDownToLine class="h-3 w-3 text-blue-500" />
									<span class="text-xs text-muted-foreground">Total RX</span>
								</div>
								<div class="text-lg font-bold font-mono">
									{formatBytes(totalRxBytes)}
								</div>
							</Card.Content>
						</Card.Root>

						<Card.Root>
							<Card.Content class="p-4">
								<div class="flex items-center gap-2 mb-1">
									<ArrowUpFromLine class="h-3 w-3 text-green-500" />
									<span class="text-xs text-muted-foreground">Total TX</span>
								</div>
								<div class="text-lg font-bold font-mono">
									{formatBytes(totalTxBytes)}
								</div>
							</Card.Content>
						</Card.Root>
					</div>

					<!-- Network Rate Chart -->
					<Card.Root>
						<Card.Header class="pb-2">
							<Card.Title class="flex items-center gap-2 text-sm">
								<Network class="h-4 w-4 text-purple-500" />
								Network I/O Rate
								<span
									class="ml-auto flex items-center gap-3 text-xs font-normal text-muted-foreground"
								>
									<span class="flex items-center gap-1">
										<span
											class="inline-block h-2 w-2 rounded-full bg-blue-500"
										></span>
										RX
									</span>
									<span class="flex items-center gap-1">
										<span
											class="inline-block h-2 w-2 rounded-full bg-green-500"
										></span>
										TX
									</span>
								</span>
							</Card.Title>
						</Card.Header>
						<Card.Content>
							{#if rxRateHistory.length < 2}
								<div
									class="flex items-center justify-center h-[200px] text-sm text-muted-foreground"
								>
									Collecting data... ({rxRateHistory.length}/2 readings)
								</div>
							{:else}
								{@const currentMax = maxRate()}
								<svg
									viewBox="0 0 {CHART_WIDTH} {CHART_HEIGHT}"
									class="w-full"
									style="height: 200px;"
									preserveAspectRatio="none"
								>
									<!-- Grid lines and Y-axis labels -->
									{#each getYGridValues(currentMax) as yVal}
										{@const yPos = dataToY(yVal, currentMax)}
										<line
											x1={PADDING_LEFT}
											y1={yPos}
											x2={CHART_WIDTH - PADDING_RIGHT}
											y2={yPos}
											stroke="currentColor"
											stroke-opacity="0.1"
											stroke-dasharray="4"
										/>
										<text
											x={PADDING_LEFT - 4}
											y={yPos + 3}
											fill="currentColor"
											fill-opacity="0.5"
											font-size="9"
											text-anchor="end"
										>
											{formatRate(yVal)}
										</text>
									{/each}

									<!-- X-axis time labels -->
									{#each timeLabels as label, i}
										{#if i % Math.max(1, Math.floor(timeLabels.length / 6)) === 0}
											{@const xPos = dataToX(i, timeLabels.length)}
											<text
												x={xPos}
												y={CHART_HEIGHT - 5}
												fill="currentColor"
												fill-opacity="0.4"
												font-size="8"
												text-anchor="middle"
											>
												{label}
											</text>
										{/if}
									{/each}

									<!-- RX area + line -->
									<polygon
										points={generateAreaPoints(rxRateHistory, currentMax)}
										fill="rgb(59,130,246)"
										fill-opacity="0.15"
									/>
									<polyline
										points={generatePolylinePoints(rxRateHistory, currentMax)}
										fill="none"
										stroke="rgb(59,130,246)"
										stroke-width="2"
										stroke-linejoin="round"
									/>

									<!-- TX area + line -->
									<polygon
										points={generateAreaPoints(txRateHistory, currentMax)}
										fill="rgb(34,197,94)"
										fill-opacity="0.15"
									/>
									<polyline
										points={generatePolylinePoints(txRateHistory, currentMax)}
										fill="none"
										stroke="rgb(34,197,94)"
										stroke-width="2"
										stroke-linejoin="round"
									/>
								</svg>
							{/if}
						</Card.Content>
					</Card.Root>

					<!-- Peak Rates -->
					<Card.Root>
						<Card.Header class="pb-2">
							<Card.Title class="text-sm">Peak Rates</Card.Title>
						</Card.Header>
						<Card.Content>
							<div class="grid grid-cols-2 gap-4">
								<div class="text-center p-3 bg-muted/50 rounded-lg">
									<div class="text-lg font-semibold font-mono">
										{formatRate(peakRxRate)}
									</div>
									<div class="text-sm text-muted-foreground">
										Peak RX Rate
									</div>
								</div>
								<div class="text-center p-3 bg-muted/50 rounded-lg">
									<div class="text-lg font-semibold font-mono">
										{formatRate(peakTxRate)}
									</div>
									<div class="text-sm text-muted-foreground">
										Peak TX Rate
									</div>
								</div>
							</div>
						</Card.Content>
					</Card.Root>
				</div>
			</ScrollArea>
		</div>
	</Sheet.Content>
</Sheet.Root>
