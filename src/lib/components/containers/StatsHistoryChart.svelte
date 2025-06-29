<script lang="ts">
import { onDestroy } from "svelte";
import {
	Activity,
	Cpu,
	MemoryStick,
	Network,
	HardDrive,
	Clock,
	TrendingUp,
	TrendingDown,
	Minus,
	Trash2,
} from "lucide-svelte";

import { Button } from "$lib/components/ui/button";
import { Badge } from "$lib/components/ui/badge";
import * as Card from "$lib/components/ui/card";
import * as Sheet from "$lib/components/ui/sheet";
import * as Tabs from "$lib/components/ui/tabs";
import { ScrollArea } from "$lib/components/ui/scroll-area";
import { Separator } from "$lib/components/ui/separator";

import {
	statsHistoryStore,
	type StatsHistoryEntry,
} from "$lib/stores/stats-history.svelte";

interface Props {
	containerId: string;
	containerName: string;
	open: boolean;
	onOpenChange: (open: boolean) => void;
}

const { containerId, containerName, open, onOpenChange }: Props = $props();

let activeTab = $state<"cpu" | "memory" | "network" | "io">("cpu");
let timeRange = $state<number>(10); // minutes

const TIME_RANGES = [
	{ label: "10min", minutes: 10 },
	{ label: "30min", minutes: 30 },
	{ label: "1hr", minutes: 60 },
	{ label: "6hr", minutes: 360 },
] as const;

const CHART_WIDTH = 700;
const CHART_HEIGHT = 200;
const CHART_PADDING_LEFT = 60;
const CHART_PADDING_BOTTOM = 24;
const PLOT_WIDTH = CHART_WIDTH - CHART_PADDING_LEFT;
const PLOT_HEIGHT = CHART_HEIGHT - CHART_PADDING_BOTTOM;

const filteredData = $derived.by(() => {
	if (!open) return [] as StatsHistoryEntry[];
	const now = Date.now();
	const fromTs = now - timeRange * 60 * 1000;
	return statsHistoryStore.getHistoryRange(containerId, fromTs, now);
});

const hasData = $derived(filteredData.length > 0);

const cpuSummary = $derived.by(() => {
	if (filteredData.length === 0) return { avg: 0, peak: 0, current: 0 };
	const values = filteredData.map((e) => e.cpu_percent);
	const current = values[values.length - 1];
	const peak = Math.max(...values);
	const avg = Math.round(values.reduce((a, b) => a + b, 0) / values.length);
	return { avg, peak, current };
});

const memorySummary = $derived.by(() => {
	if (filteredData.length === 0)
		return { avg: 0, peak: 0, current: 0, currentBytes: 0, limitBytes: 0 };
	const values = filteredData.map((e) => e.memory_percent);
	const current = values[values.length - 1];
	const peak = Math.max(...values);
	const avg = Math.round(values.reduce((a, b) => a + b, 0) / values.length);
	const last = filteredData[filteredData.length - 1];
	return {
		avg,
		peak,
		current,
		currentBytes: last.memory_usage,
		limitBytes: last.memory_limit,
	};
});

const networkSummary = $derived.by(() => {
	if (filteredData.length < 2)
		return { avgRxRate: 0, avgTxRate: 0, peakRxRate: 0, peakTxRate: 0, totalRx: 0, totalTx: 0 };

	const rxRates: number[] = [];
	const txRates: number[] = [];
	for (let i = 1; i < filteredData.length; i++) {
		const dt = (filteredData[i].timestamp - filteredData[i - 1].timestamp) / 1000;
		if (dt <= 0) continue;
		const rxDelta = Math.max(0, filteredData[i].network_rx - filteredData[i - 1].network_rx);
		const txDelta = Math.max(0, filteredData[i].network_tx - filteredData[i - 1].network_tx);
		rxRates.push(rxDelta / dt);
		txRates.push(txDelta / dt);
	}

	const last = filteredData[filteredData.length - 1];
	const first = filteredData[0];
	return {
		avgRxRate: rxRates.length > 0 ? rxRates.reduce((a, b) => a + b, 0) / rxRates.length : 0,
		avgTxRate: txRates.length > 0 ? txRates.reduce((a, b) => a + b, 0) / txRates.length : 0,
		peakRxRate: rxRates.length > 0 ? Math.max(...rxRates) : 0,
		peakTxRate: txRates.length > 0 ? Math.max(...txRates) : 0,
		totalRx: Math.max(0, last.network_rx - first.network_rx),
		totalTx: Math.max(0, last.network_tx - first.network_tx),
	};
});

const ioSummary = $derived.by(() => {
	if (filteredData.length < 2) return { totalRead: 0, totalWrite: 0, avgReadRate: 0, avgWriteRate: 0 };

	const last = filteredData[filteredData.length - 1];
	const first = filteredData[0];
	const durationSec = (last.timestamp - first.timestamp) / 1000;

	const totalRead = Math.max(0, last.block_read - first.block_read);
	const totalWrite = Math.max(0, last.block_write - first.block_write);

	return {
		totalRead,
		totalWrite,
		avgReadRate: durationSec > 0 ? totalRead / durationSec : 0,
		avgWriteRate: durationSec > 0 ? totalWrite / durationSec : 0,
	};
});

function formatBytes(bytes: number): string {
	if (bytes === 0) return "0 B";
	const k = 1024;
	const sizes = ["B", "KB", "MB", "GB", "TB"];
	const i = Math.floor(Math.log(Math.abs(bytes)) / Math.log(k));
	return `${Math.round((bytes / k ** i) * 100) / 100} ${sizes[i]}`;
}

function formatBytesPerSec(bps: number): string {
	return `${formatBytes(bps)}/s`;
}

function formatTime(ts: number): string {
	const d = new Date(ts);
	return d.toLocaleTimeString("en-US", {
		hour12: false,
		hour: "2-digit",
		minute: "2-digit",
		second: "2-digit",
	});
}

function formatTimeShort(ts: number): string {
	const d = new Date(ts);
	return d.toLocaleTimeString("en-US", {
		hour12: false,
		minute: "2-digit",
		second: "2-digit",
	});
}

// svg point-string builders below, all in the 0..PLOT coordinate space
function generateLinePoints(
	data: { x: number; y: number }[],
): string {
	if (data.length < 2) return "";
	return data.map((p) => `${p.x},${p.y}`).join(" ");
}

function generateAreaPoints(data: { x: number; y: number }[]): string {
	if (data.length < 2) return "";
	const linePoints = data.map((p) => `${p.x},${p.y}`).join(" ");
	const firstX = data[0].x;
	const lastX = data[data.length - 1].x;
	return `${firstX},${PLOT_HEIGHT} ${linePoints} ${lastX},${PLOT_HEIGHT}`;
}

function mapDataToPoints(
	entries: StatsHistoryEntry[],
	accessor: (e: StatsHistoryEntry) => number,
	maxValue: number,
): { x: number; y: number }[] {
	if (entries.length < 2 || maxValue === 0) return [];
	const minTs = entries[0].timestamp;
	const maxTs = entries[entries.length - 1].timestamp;
	const tsRange = maxTs - minTs;
	if (tsRange === 0) return [];

	return entries.map((e) => ({
		x: ((e.timestamp - minTs) / tsRange) * PLOT_WIDTH,
		y: PLOT_HEIGHT - (Math.min(accessor(e), maxValue) / maxValue) * PLOT_HEIGHT,
	}));
}

function computeRates(
	entries: StatsHistoryEntry[],
	accessor: (e: StatsHistoryEntry) => number,
): { timestamp: number; rate: number }[] {
	if (entries.length < 2) return [];
	const rates: { timestamp: number; rate: number }[] = [];
	for (let i = 1; i < entries.length; i++) {
		const dt = (entries[i].timestamp - entries[i - 1].timestamp) / 1000;
		if (dt <= 0) {
			rates.push({ timestamp: entries[i].timestamp, rate: 0 });
			continue;
		}
		const delta = Math.max(0, accessor(entries[i]) - accessor(entries[i - 1]));
		rates.push({ timestamp: entries[i].timestamp, rate: delta / dt });
	}
	return rates;
}

function mapRatesToPoints(
	rates: { timestamp: number; rate: number }[],
	entries: StatsHistoryEntry[],
	maxValue: number,
): { x: number; y: number }[] {
	if (rates.length < 2 || maxValue === 0) return [];
	const minTs = entries[0].timestamp;
	const maxTs = entries[entries.length - 1].timestamp;
	const tsRange = maxTs - minTs;
	if (tsRange === 0) return [];

	return rates.map((r) => ({
		x: ((r.timestamp - minTs) / tsRange) * PLOT_WIDTH,
		y: PLOT_HEIGHT - (Math.min(r.rate, maxValue) / maxValue) * PLOT_HEIGHT,
	}));
}

function percentYLabels(): { value: number; y: number; label: string }[] {
	return [0, 25, 50, 75, 100].map((v) => ({
		value: v,
		y: PLOT_HEIGHT - (v / 100) * PLOT_HEIGHT,
		label: `${v}%`,
	}));
}

function byteYLabels(maxVal: number): { value: number; y: number; label: string }[] {
	if (maxVal === 0) return [];
	const steps = [0, 0.25, 0.5, 0.75, 1];
	return steps.map((f) => ({
		value: maxVal * f,
		y: PLOT_HEIGHT - f * PLOT_HEIGHT,
		label: formatBytesPerSec(maxVal * f),
	}));
}

function timeXLabels(
	entries: StatsHistoryEntry[],
	count = 6,
): { x: number; label: string }[] {
	if (entries.length < 2) return [];
	const minTs = entries[0].timestamp;
	const maxTs = entries[entries.length - 1].timestamp;
	const tsRange = maxTs - minTs;
	if (tsRange === 0) return [];

	const labels: { x: number; label: string }[] = [];
	for (let i = 0; i <= count; i++) {
		const ts = minTs + (tsRange * i) / count;
		labels.push({
			x: (i / count) * PLOT_WIDTH,
			label: formatTimeShort(ts),
		});
	}
	return labels;
}

function getTrendClass(current: number, avg: number): string {
	if (current > avg * 1.1) return "text-red-500";
	if (current < avg * 0.9) return "text-green-500";
	return "text-muted-foreground";
}

function clearContainerHistory() {
	statsHistoryStore.clearHistory(containerId);
}
</script>

<Sheet.Root {open} {onOpenChange}>
	<Sheet.Content side="right" class="w-full sm:max-w-5xl flex flex-col">
		<Sheet.Header class="space-y-4 flex-shrink-0">
			<div class="flex items-center justify-between">
				<div class="space-y-1">
					<Sheet.Title class="flex items-center gap-2">
						<Activity class="h-5 w-5" />
						Stats History
					</Sheet.Title>
					<Sheet.Description>
						Historical performance data for <span class="font-mono font-medium"
							>{containerName}</span
						>
					</Sheet.Description>
				</div>

				<div class="flex items-center gap-2">
					<Button
						variant="outline"
						size="sm"
						onclick={clearContainerHistory}
						disabled={!hasData}
					>
						<Trash2 class="mr-2 h-4 w-4" />
						Clear History
					</Button>
				</div>
			</div>

			<!-- Time range selector -->
			<div class="flex items-center gap-2">
				<Clock class="h-4 w-4 text-muted-foreground" />
				<span class="text-sm text-muted-foreground">Time range:</span>
				{#each TIME_RANGES as range}
					<Button
						variant={timeRange === range.minutes ? "default" : "outline"}
						size="sm"
						class="h-7 px-3 text-xs"
						onclick={() => (timeRange = range.minutes)}
					>
						{range.label}
					</Button>
				{/each}
				{#if hasData}
					<Badge variant="secondary" class="ml-auto text-xs">
						{filteredData.length} data points
					</Badge>
				{/if}
			</div>
		</Sheet.Header>

		<div class="flex-1 min-h-0 mt-4">
			<ScrollArea class="h-full">
				<div class="space-y-4 p-1">
					{#if !hasData}
						<div
							class="flex flex-col items-center justify-center h-64 text-center"
						>
							<Activity
								class="mb-4 h-12 w-12 text-muted-foreground/50"
							/>
							<h3 class="mb-2 text-lg font-semibold">
								No historical data
							</h3>
							<p class="text-sm text-muted-foreground max-w-md">
								Stats history will be recorded when the container
								stats viewer is active with live updates enabled.
							</p>
						</div>
					{:else}
						<!-- Tab navigation -->
						<Tabs.Root bind:value={activeTab}>
							<Tabs.List class="grid w-full grid-cols-4">
								<Tabs.Trigger value="cpu" class="flex items-center gap-1.5">
									<Cpu class="h-3.5 w-3.5" />
									CPU
								</Tabs.Trigger>
								<Tabs.Trigger value="memory" class="flex items-center gap-1.5">
									<MemoryStick class="h-3.5 w-3.5" />
									Memory
								</Tabs.Trigger>
								<Tabs.Trigger value="network" class="flex items-center gap-1.5">
									<Network class="h-3.5 w-3.5" />
									Network
								</Tabs.Trigger>
								<Tabs.Trigger value="io" class="flex items-center gap-1.5">
									<HardDrive class="h-3.5 w-3.5" />
									I/O
								</Tabs.Trigger>
							</Tabs.List>

							<!-- CPU Tab -->
							<Tabs.Content value="cpu" class="space-y-4 mt-4">
								<div class="grid grid-cols-3 gap-4">
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Average
											</div>
											<div class="text-2xl font-bold">
												{cpuSummary.avg}%
											</div>
										</Card.Content>
									</Card.Root>
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Peak
											</div>
											<div class="text-2xl font-bold text-red-500">
												{cpuSummary.peak}%
											</div>
										</Card.Content>
									</Card.Root>
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Current
											</div>
											<div
												class="text-2xl font-bold {getTrendClass(cpuSummary.current, cpuSummary.avg)}"
											>
												{cpuSummary.current}%
											</div>
										</Card.Content>
									</Card.Root>
								</div>

								<!-- CPU Chart -->
								<Card.Root>
									<Card.Header class="pb-2">
										<Card.Title
											class="flex items-center gap-2 text-sm"
										>
											<Cpu class="h-4 w-4 text-blue-500" />
											CPU Usage Over Time
										</Card.Title>
									</Card.Header>
									<Card.Content>
										{@const cpuPoints = mapDataToPoints(filteredData, (e) => e.cpu_percent, 100)}
										{@const xLabels = timeXLabels(filteredData)}
										<svg
											viewBox="0 0 {CHART_WIDTH} {CHART_HEIGHT}"
											class="w-full"
											style="height: 220px;"
											preserveAspectRatio="none"
										>
											<g transform="translate({CHART_PADDING_LEFT}, 0)">
												{#each percentYLabels() as yl}
													<line
														x1="0"
														y1={yl.y}
														x2={PLOT_WIDTH}
														y2={yl.y}
														stroke="currentColor"
														stroke-opacity="0.1"
														stroke-dasharray="4"
													/>
													<text
														x="-8"
														y={yl.y + 4}
														fill="currentColor"
														fill-opacity="0.5"
														font-size="10"
														text-anchor="end"
													>{yl.label}</text>
												{/each}
												{#each xLabels as xl}
													<text
														x={xl.x}
														y={CHART_HEIGHT - 4}
														fill="currentColor"
														fill-opacity="0.4"
														font-size="9"
														text-anchor="middle"
													>{xl.label}</text>
												{/each}
												{#if cpuPoints.length >= 2}
													<polygon
														points={generateAreaPoints(cpuPoints)}
														fill="rgb(59,130,246)"
														fill-opacity="0.2"
													/>
													<polyline
														points={generateLinePoints(cpuPoints)}
														fill="none"
														stroke="rgb(59,130,246)"
														stroke-width="2"
														stroke-linejoin="round"
													/>
												{/if}
											</g>
										</svg>
									</Card.Content>
								</Card.Root>
							</Tabs.Content>

							<!-- Memory Tab -->
							<Tabs.Content value="memory" class="space-y-4 mt-4">
								<div class="grid grid-cols-3 gap-4">
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Average
											</div>
											<div class="text-2xl font-bold">
												{memorySummary.avg}%
											</div>
										</Card.Content>
									</Card.Root>
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Peak
											</div>
											<div class="text-2xl font-bold text-red-500">
												{memorySummary.peak}%
											</div>
										</Card.Content>
									</Card.Root>
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Current
											</div>
											<div
												class="text-2xl font-bold {getTrendClass(memorySummary.current, memorySummary.avg)}"
											>
												{memorySummary.current}%
											</div>
											<div class="text-xs text-muted-foreground mt-1">
												{formatBytes(memorySummary.currentBytes)} / {formatBytes(memorySummary.limitBytes)}
											</div>
										</Card.Content>
									</Card.Root>
								</div>

								<Card.Root>
									<Card.Header class="pb-2">
										<Card.Title
											class="flex items-center gap-2 text-sm"
										>
											<MemoryStick class="h-4 w-4 text-green-500" />
											Memory Usage Over Time
										</Card.Title>
									</Card.Header>
									<Card.Content>
										{@const memPoints = mapDataToPoints(filteredData, (e) => e.memory_percent, 100)}
										{@const xLabels = timeXLabels(filteredData)}
										<svg
											viewBox="0 0 {CHART_WIDTH} {CHART_HEIGHT}"
											class="w-full"
											style="height: 220px;"
											preserveAspectRatio="none"
										>
											<g transform="translate({CHART_PADDING_LEFT}, 0)">
												{#each percentYLabels() as yl}
													<line
														x1="0"
														y1={yl.y}
														x2={PLOT_WIDTH}
														y2={yl.y}
														stroke="currentColor"
														stroke-opacity="0.1"
														stroke-dasharray="4"
													/>
													<text
														x="-8"
														y={yl.y + 4}
														fill="currentColor"
														fill-opacity="0.5"
														font-size="10"
														text-anchor="end"
													>{yl.label}</text>
												{/each}
												{#each xLabels as xl}
													<text
														x={xl.x}
														y={CHART_HEIGHT - 4}
														fill="currentColor"
														fill-opacity="0.4"
														font-size="9"
														text-anchor="middle"
													>{xl.label}</text>
												{/each}
												{#if memPoints.length >= 2}
													<polygon
														points={generateAreaPoints(memPoints)}
														fill="rgb(34,197,94)"
														fill-opacity="0.2"
													/>
													<polyline
														points={generateLinePoints(memPoints)}
														fill="none"
														stroke="rgb(34,197,94)"
														stroke-width="2"
														stroke-linejoin="round"
													/>
												{/if}
											</g>
										</svg>
									</Card.Content>
								</Card.Root>
							</Tabs.Content>

							<!-- Network Tab -->
							<Tabs.Content value="network" class="space-y-4 mt-4">
								<div class="grid grid-cols-3 gap-4">
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Avg RX Rate
											</div>
											<div class="text-lg font-bold">
												{formatBytesPerSec(networkSummary.avgRxRate)}
											</div>
										</Card.Content>
									</Card.Root>
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Avg TX Rate
											</div>
											<div class="text-lg font-bold">
												{formatBytesPerSec(networkSummary.avgTxRate)}
											</div>
										</Card.Content>
									</Card.Root>
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Total Transferred
											</div>
											<div class="text-lg font-bold">
												{formatBytes(networkSummary.totalRx + networkSummary.totalTx)}
											</div>
											<div class="text-xs text-muted-foreground mt-1">
												RX: {formatBytes(networkSummary.totalRx)} / TX: {formatBytes(networkSummary.totalTx)}
											</div>
										</Card.Content>
									</Card.Root>
								</div>

								<Card.Root>
									<Card.Header class="pb-2">
										<Card.Title
											class="flex items-center gap-2 text-sm"
										>
											<Network class="h-4 w-4 text-purple-500" />
											Network I/O Rate
											<span
												class="ml-auto flex items-center gap-3 text-xs font-normal text-muted-foreground"
											>
												<span class="flex items-center gap-1"
													><span
														class="inline-block h-2 w-2 rounded-full bg-purple-500"
													></span> RX</span
												>
												<span class="flex items-center gap-1"
													><span
														class="inline-block h-2 w-2 rounded-full bg-orange-500"
													></span> TX</span
												>
											</span>
										</Card.Title>
									</Card.Header>
									<Card.Content>
										{@const rxRates = computeRates(filteredData, (e) => e.network_rx)}
										{@const txRates = computeRates(filteredData, (e) => e.network_tx)}
										{@const maxNetRate = Math.max(
											1,
											...rxRates.map((r) => r.rate),
											...txRates.map((r) => r.rate),
										)}
										{@const rxPoints = mapRatesToPoints(rxRates, filteredData, maxNetRate)}
										{@const txPoints = mapRatesToPoints(txRates, filteredData, maxNetRate)}
										{@const xLabels = timeXLabels(filteredData)}
										{@const yLabels = byteYLabels(maxNetRate)}
										<svg
											viewBox="0 0 {CHART_WIDTH} {CHART_HEIGHT}"
											class="w-full"
											style="height: 220px;"
											preserveAspectRatio="none"
										>
											<g transform="translate({CHART_PADDING_LEFT}, 0)">
												{#each yLabels as yl}
													<line
														x1="0"
														y1={yl.y}
														x2={PLOT_WIDTH}
														y2={yl.y}
														stroke="currentColor"
														stroke-opacity="0.1"
														stroke-dasharray="4"
													/>
													<text
														x="-8"
														y={yl.y + 4}
														fill="currentColor"
														fill-opacity="0.5"
														font-size="9"
														text-anchor="end"
													>{yl.label}</text>
												{/each}
												{#each xLabels as xl}
													<text
														x={xl.x}
														y={CHART_HEIGHT - 4}
														fill="currentColor"
														fill-opacity="0.4"
														font-size="9"
														text-anchor="middle"
													>{xl.label}</text>
												{/each}
												{#if rxPoints.length >= 2}
													<polygon
														points={generateAreaPoints(rxPoints)}
														fill="rgb(168,85,247)"
														fill-opacity="0.15"
													/>
													<polyline
														points={generateLinePoints(rxPoints)}
														fill="none"
														stroke="rgb(168,85,247)"
														stroke-width="2"
														stroke-linejoin="round"
													/>
												{/if}
												{#if txPoints.length >= 2}
													<polygon
														points={generateAreaPoints(txPoints)}
														fill="rgb(249,115,22)"
														fill-opacity="0.15"
													/>
													<polyline
														points={generateLinePoints(txPoints)}
														fill="none"
														stroke="rgb(249,115,22)"
														stroke-width="2"
														stroke-linejoin="round"
													/>
												{/if}
											</g>
										</svg>
									</Card.Content>
								</Card.Root>
							</Tabs.Content>

							<!-- I/O Tab -->
							<Tabs.Content value="io" class="space-y-4 mt-4">
								<div class="grid grid-cols-2 gap-4">
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Total Read
											</div>
											<div class="text-lg font-bold">
												{formatBytes(ioSummary.totalRead)}
											</div>
											<div class="text-xs text-muted-foreground mt-1">
												avg {formatBytesPerSec(ioSummary.avgReadRate)}
											</div>
										</Card.Content>
									</Card.Root>
									<Card.Root>
										<Card.Content class="pt-4 pb-3 text-center">
											<div class="text-xs text-muted-foreground mb-1">
												Total Write
											</div>
											<div class="text-lg font-bold">
												{formatBytes(ioSummary.totalWrite)}
											</div>
											<div class="text-xs text-muted-foreground mt-1">
												avg {formatBytesPerSec(ioSummary.avgWriteRate)}
											</div>
										</Card.Content>
									</Card.Root>
								</div>

								<Card.Root>
									<Card.Header class="pb-2">
										<Card.Title
											class="flex items-center gap-2 text-sm"
										>
											<HardDrive class="h-4 w-4 text-amber-500" />
											Block I/O Rate
											<span
												class="ml-auto flex items-center gap-3 text-xs font-normal text-muted-foreground"
											>
												<span class="flex items-center gap-1"
													><span
														class="inline-block h-2 w-2 rounded-full bg-amber-500"
													></span> Read</span
												>
												<span class="flex items-center gap-1"
													><span
														class="inline-block h-2 w-2 rounded-full bg-rose-500"
													></span> Write</span
												>
											</span>
										</Card.Title>
									</Card.Header>
									<Card.Content>
										{@const readRates = computeRates(filteredData, (e) => e.block_read)}
										{@const writeRates = computeRates(filteredData, (e) => e.block_write)}
										{@const maxIORate = Math.max(
											1,
											...readRates.map((r) => r.rate),
											...writeRates.map((r) => r.rate),
										)}
										{@const readPoints = mapRatesToPoints(readRates, filteredData, maxIORate)}
										{@const writePoints = mapRatesToPoints(writeRates, filteredData, maxIORate)}
										{@const xLabels = timeXLabels(filteredData)}
										{@const yLabels = byteYLabels(maxIORate)}
										<svg
											viewBox="0 0 {CHART_WIDTH} {CHART_HEIGHT}"
											class="w-full"
											style="height: 220px;"
											preserveAspectRatio="none"
										>
											<g transform="translate({CHART_PADDING_LEFT}, 0)">
												{#each yLabels as yl}
													<line
														x1="0"
														y1={yl.y}
														x2={PLOT_WIDTH}
														y2={yl.y}
														stroke="currentColor"
														stroke-opacity="0.1"
														stroke-dasharray="4"
													/>
													<text
														x="-8"
														y={yl.y + 4}
														fill="currentColor"
														fill-opacity="0.5"
														font-size="9"
														text-anchor="end"
													>{yl.label}</text>
												{/each}
												{#each xLabels as xl}
													<text
														x={xl.x}
														y={CHART_HEIGHT - 4}
														fill="currentColor"
														fill-opacity="0.4"
														font-size="9"
														text-anchor="middle"
													>{xl.label}</text>
												{/each}
												{#if readPoints.length >= 2}
													<polygon
														points={generateAreaPoints(readPoints)}
														fill="rgb(245,158,11)"
														fill-opacity="0.15"
													/>
													<polyline
														points={generateLinePoints(readPoints)}
														fill="none"
														stroke="rgb(245,158,11)"
														stroke-width="2"
														stroke-linejoin="round"
													/>
												{/if}
												{#if writePoints.length >= 2}
													<polygon
														points={generateAreaPoints(writePoints)}
														fill="rgb(244,63,94)"
														fill-opacity="0.15"
													/>
													<polyline
														points={generateLinePoints(writePoints)}
														fill="none"
														stroke="rgb(244,63,94)"
														stroke-width="2"
														stroke-linejoin="round"
													/>
												{/if}
											</g>
										</svg>
									</Card.Content>
								</Card.Root>
							</Tabs.Content>
						</Tabs.Root>
					{/if}
				</div>
			</ScrollArea>
		</div>
	</Sheet.Content>
</Sheet.Root>
