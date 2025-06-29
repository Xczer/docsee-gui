// polls running container stats and fires a notification when cpu/mem crosses the limit

import { getContainerStats, getContainers } from "$lib/services/tauri-commands";
import type { ContainerStats } from "$lib/types/container";
import { notificationsStore } from "./notifications.svelte";
import { settingsStore } from "./settings.svelte";

export interface ResourceAlert {
	containerId: string;
	containerName: string;
	metric: "cpu" | "memory" | "disk";
	value: number;
	threshold: number;
	timestamp: number;
}

// 5 min gap per container+metric so we dont spam
const COOLDOWN_MS = 5 * 60 * 1000;

function computeCpuPercent(stats: ContainerStats): number {
	if (!stats.cpu_stats || !stats.precpu_stats) return 0;

	const cpuDelta =
		stats.cpu_stats.cpu_usage.total_usage -
		stats.precpu_stats.cpu_usage.total_usage;
	const systemDelta =
		stats.cpu_stats.system_cpu_usage - stats.precpu_stats.system_cpu_usage;
	const onlineCpus = stats.cpu_stats.online_cpus || 1;

	if (systemDelta > 0 && cpuDelta > 0) {
		return Math.round((cpuDelta / systemDelta) * onlineCpus * 100);
	}
	return 0;
}

function computeMemoryPercent(stats: ContainerStats): number {
	if (!stats.memory_stats) return 0;
	const usage = stats.memory_stats.usage || 0;
	const limit = stats.memory_stats.limit || 1;
	return Math.round((usage / limit) * 100);
}

function computeBlockIOBytes(stats: ContainerStats): {
	read: number;
	write: number;
} {
	if (!stats.blkio_stats?.io_service_bytes_recursive) {
		return { read: 0, write: 0 };
	}
	let read = 0;
	let write = 0;
	for (const io of stats.blkio_stats.io_service_bytes_recursive) {
		if (io.op === "Read") read += io.value;
		if (io.op === "Write") write += io.value;
	}
	return { read, write };
}

class ResourceMonitorStore {
	private _isMonitoring = $state(false);
	private _alerts = $state<Map<string, ResourceAlert>>(new Map());
	private _intervalId: ReturnType<typeof setInterval> | null = null;
	private _cooldowns = new Map<string, number>();

	get isMonitoring() {
		return this._isMonitoring;
	}

	get activeAlerts(): ResourceAlert[] {
		return [...this._alerts.values()];
	}

	get alertCount(): number {
		return this._alerts.size;
	}

	start(intervalMs = 30000) {
		if (this._isMonitoring) return;

		this._isMonitoring = true;
		this.checkAllContainers();
		this._intervalId = setInterval(() => {
			this.checkAllContainers();
		}, intervalMs);
	}

	stop() {
		this._isMonitoring = false;
		if (this._intervalId) {
			clearInterval(this._intervalId);
			this._intervalId = null;
		}
	}

	clearAlerts() {
		this._alerts = new Map();
	}

	dismissAlert(alertKey: string) {
		const newAlerts = new Map(this._alerts);
		newAlerts.delete(alertKey);
		this._alerts = newAlerts;
	}

	private async checkAllContainers() {
		const resourceSettings = settingsStore.resourceSettings;

		if (!resourceSettings.enableResourceWarnings) return;

		try {
			const containers = await getContainers(false);
			const runningContainers = containers.filter((c) => c.state === "running");

			for (const container of runningContainers) {
				try {
					const stats = await getContainerStats(container.id);
					if (!stats) continue;

					const containerName =
						container.names[0]?.replace(/^\//, "") || container.id.slice(0, 12);

					const cpuPercent = computeCpuPercent(stats);
					this.checkThreshold(
						container.id,
						containerName,
						"cpu",
						cpuPercent,
						resourceSettings.cpuWarningThreshold,
					);

					const memPercent = computeMemoryPercent(stats);
					this.checkThreshold(
						container.id,
						containerName,
						"memory",
						memPercent,
						resourceSettings.memoryWarningThreshold,
					);

					// docker stats has no disk % so we only alert on cpu + memory for now
				} catch {
					// paused/dead containers throw on stats, just move on
				}
			}

			const runningIds = new Set(runningContainers.map((c) => c.id));
			const newAlerts = new Map(this._alerts);
			let changed = false;
			for (const [key, alert] of newAlerts) {
				if (!runningIds.has(alert.containerId)) {
					newAlerts.delete(key);
					changed = true;
				}
			}
			if (changed) {
				this._alerts = newAlerts;
			}
		} catch (err) {
			console.error("[ResourceMonitor] Failed to check containers:", err);
		}
	}

	private checkThreshold(
		containerId: string,
		containerName: string,
		metric: "cpu" | "memory" | "disk",
		value: number,
		threshold: number,
	) {
		const alertKey = `${containerId}:${metric}`;
		const now = Date.now();

		if (value >= threshold) {
			const newAlerts = new Map(this._alerts);
			newAlerts.set(alertKey, {
				containerId,
				containerName,
				metric,
				value,
				threshold,
				timestamp: now,
			});
			this._alerts = newAlerts;

			// respect cooldown warna har cycle pe notification aayega
			const lastNotified = this._cooldowns.get(alertKey) ?? 0;
			if (now - lastNotified >= COOLDOWN_MS) {
				this._cooldowns.set(alertKey, now);

				const metricLabel =
					metric === "cpu" ? "CPU" : metric === "memory" ? "Memory" : "Disk";

				notificationsStore.addNotification(
					`${metricLabel} Alert: ${containerName}`,
					`${metricLabel} usage is at ${value}% (threshold: ${threshold}%). Container: ${containerName}`,
					"warning",
					"resource-monitor",
					"/containers",
				);
			}
		} else {
			// back under threshold, clear the alert
			if (this._alerts.has(alertKey)) {
				const newAlerts = new Map(this._alerts);
				newAlerts.delete(alertKey);
				this._alerts = newAlerts;
			}
		}
	}
}

export const resourceMonitorStore = new ResourceMonitorStore();
