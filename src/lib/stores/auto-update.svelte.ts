import { handleTauriError } from "$lib/services/tauri-commands";
import { invoke } from "@tauri-apps/api/core";

export interface ImageUpdateStatus {
	update_available: boolean;
	current_digest: string;
	latest_digest: string;
	image_ref: string;
}

export interface AutoUpdateResult {
	success: boolean;
	old_image_id: string;
	new_image_id: string;
	new_container_id: string;
	message: string;
}

export interface AutoUpdateConfig {
	enabled: boolean;
	schedule: "manual" | "daily" | "weekly";
	lastChecked: number | null;
}

const STORAGE_KEY = "docsee-auto-update-config";

function loadFromStorage(): Map<string, AutoUpdateConfig> {
	try {
		const raw = localStorage.getItem(STORAGE_KEY);
		if (!raw) return new Map();
		const parsed = JSON.parse(raw);
		return new Map(Object.entries(parsed));
	} catch {
		return new Map();
	}
}

function saveToStorage(configs: Map<string, AutoUpdateConfig>) {
	try {
		const obj: Record<string, AutoUpdateConfig> = {};
		configs.forEach((v, k) => {
			obj[k] = v;
		});
		localStorage.setItem(STORAGE_KEY, JSON.stringify(obj));
	} catch {
		// localStorage can throw in private mode etc, just ignore
	}
}

class AutoUpdateStore {
	private _enabledContainers = $state<Map<string, AutoUpdateConfig>>(new Map());
	private _updateStatuses = $state<Map<string, ImageUpdateStatus>>(new Map());
	private _checking = $state<Set<string>>(new Set());
	private _updating = $state<Set<string>>(new Set());
	private _error = $state<string | null>(null);
	private _schedulerInterval: ReturnType<typeof setInterval> | null = null;

	constructor() {
		this._enabledContainers = loadFromStorage();
	}

	get enabledContainers() {
		return this._enabledContainers;
	}

	get updateStatuses() {
		return this._updateStatuses;
	}

	get error() {
		return this._error;
	}

	isChecking(containerId: string): boolean {
		return this._checking.has(containerId);
	}

	isUpdating(containerId: string): boolean {
		return this._updating.has(containerId);
	}

	getConfig(containerId: string): AutoUpdateConfig | undefined {
		return this._enabledContainers.get(containerId);
	}

	getStatus(containerId: string): ImageUpdateStatus | undefined {
		return this._updateStatuses.get(containerId);
	}

	isEnabled(containerId: string): boolean {
		const config = this._enabledContainers.get(containerId);
		return config?.enabled ?? false;
	}

	toggleAutoUpdate(containerId: string, enabled?: boolean) {
		const existing = this._enabledContainers.get(containerId);
		const newEnabled = enabled ?? !(existing?.enabled ?? false);

		const updated = new Map(this._enabledContainers);
		if (newEnabled) {
			updated.set(containerId, {
				enabled: true,
				schedule: existing?.schedule ?? "manual",
				lastChecked: existing?.lastChecked ?? null,
			});
		} else {
			updated.set(containerId, {
				enabled: false,
				schedule: existing?.schedule ?? "manual",
				lastChecked: existing?.lastChecked ?? null,
			});
		}

		this._enabledContainers = updated;
		saveToStorage(this._enabledContainers);
	}

	setSchedule(containerId: string, schedule: "manual" | "daily" | "weekly") {
		const existing = this._enabledContainers.get(containerId);
		const updated = new Map(this._enabledContainers);
		updated.set(containerId, {
			enabled: existing?.enabled ?? true,
			schedule,
			lastChecked: existing?.lastChecked ?? null,
		});

		this._enabledContainers = updated;
		saveToStorage(this._enabledContainers);
	}

	async checkForUpdate(
		containerId: string,
		imageRef: string,
	): Promise<ImageUpdateStatus | null> {
		if (this._checking.has(containerId)) return null;

		try {
			this._checking = new Set([...this._checking, containerId]);
			this._error = null;

			const status: ImageUpdateStatus = await invoke("check_image_update_cmd", {
				imageRef,
			});

			const updatedStatuses = new Map(this._updateStatuses);
			updatedStatuses.set(containerId, status);
			this._updateStatuses = updatedStatuses;

			const existing = this._enabledContainers.get(containerId);
			if (existing) {
				const updatedConfigs = new Map(this._enabledContainers);
				updatedConfigs.set(containerId, {
					...existing,
					lastChecked: Date.now(),
				});
				this._enabledContainers = updatedConfigs;
				saveToStorage(this._enabledContainers);
			}

			return status;
		} catch (err) {
			console.error("Failed to check for update:", err);
			this._error = handleTauriError(err);
			return null;
		} finally {
			const newChecking = new Set(this._checking);
			newChecking.delete(containerId);
			this._checking = newChecking;
		}
	}

	async performUpdate(containerId: string): Promise<AutoUpdateResult | null> {
		if (this._updating.has(containerId)) return null;

		try {
			this._updating = new Set([...this._updating, containerId]);
			this._error = null;

			const result: AutoUpdateResult = await invoke(
				"auto_update_container_cmd",
				{
					containerId,
				},
			);

			// no longer stale, drop the status
			if (result.success) {
				const updatedStatuses = new Map(this._updateStatuses);
				updatedStatuses.delete(containerId);
				this._updateStatuses = updatedStatuses;
			}

			return result;
		} catch (err) {
			console.error("Failed to perform update:", err);
			this._error = handleTauriError(err);
			return null;
		} finally {
			const newUpdating = new Set(this._updating);
			newUpdating.delete(containerId);
			this._updating = newUpdating;
		}
	}

	async checkAllEnabled(containers: Array<{ id: string; image: string }>) {
		const enabledIds = new Set<string>();
		this._enabledContainers.forEach((config, id) => {
			if (config.enabled) enabledIds.add(id);
		});

		const toCheck = containers.filter((c) => enabledIds.has(c.id));
		for (const container of toCheck) {
			await this.checkForUpdate(container.id, container.image);
		}
	}

	get availableUpdatesCount(): number {
		let count = 0;
		for (const status of this._updateStatuses.values()) {
			if (status.update_available) count++;
		}
		return count;
	}

	startScheduler(getContainers: () => Array<{ id: string; image: string }>) {
		if (this._schedulerInterval) return;

		// wakes up hourly, actual daily/weekly gate is checked inside
		this._schedulerInterval = setInterval(
			async () => {
				const now = Date.now();
				const containers = getContainers();

				for (const [containerId, config] of this._enabledContainers) {
					if (!config.enabled || config.schedule === "manual") continue;

					const intervalMs =
						config.schedule === "daily"
							? 24 * 60 * 60 * 1000
							: 7 * 24 * 60 * 60 * 1000;

					if (!config.lastChecked || now - config.lastChecked >= intervalMs) {
						const container = containers.find((c) => c.id === containerId);
						if (container) {
							await this.checkForUpdate(containerId, container.image);
						}
					}
				}
			},
			60 * 60 * 1000,
		);
	}

	stopScheduler() {
		if (this._schedulerInterval) {
			clearInterval(this._schedulerInterval);
			this._schedulerInterval = null;
		}
	}

	// call when a container gets deleted, warna stale config pada rehta hai
	removeConfig(containerId: string) {
		const updated = new Map(this._enabledContainers);
		updated.delete(containerId);
		this._enabledContainers = updated;
		saveToStorage(this._enabledContainers);

		const updatedStatuses = new Map(this._updateStatuses);
		updatedStatuses.delete(containerId);
		this._updateStatuses = updatedStatuses;
	}

	cleanup() {
		this.stopScheduler();
	}
}

export const autoUpdateStore = new AutoUpdateStore();
