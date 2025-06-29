// ring buffer of past container stats, capped so localStorage doesnt balloon
// 360 points = ~1hr at 10s poll

export interface StatsHistoryEntry {
	timestamp: number;
	cpu_percent: number;
	memory_usage: number;
	memory_limit: number;
	memory_percent: number;
	network_rx: number;
	network_tx: number;
	block_read: number;
	block_write: number;
	pids: number;
}

const STORAGE_KEY = "docsee-stats-history";
const MAX_ENTRIES = 360;
// debounce writes, stats come in fast and localStorage is slow
const SAVE_DEBOUNCE_MS = 10_000;

function loadFromStorage(): Map<string, StatsHistoryEntry[]> {
	try {
		const raw = localStorage.getItem(STORAGE_KEY);
		if (raw) {
			const parsed = JSON.parse(raw) as Record<string, StatsHistoryEntry[]>;
			if (typeof parsed === "object" && parsed !== null) {
				const map = new Map<string, StatsHistoryEntry[]>();
				for (const [id, entries] of Object.entries(parsed)) {
					if (Array.isArray(entries)) {
						map.set(id, entries.slice(-MAX_ENTRIES));
					}
				}
				return map;
			}
		}
	} catch {
		// bad json, start empty
	}
	return new Map();
}

function saveToStorage(history: Map<string, StatsHistoryEntry[]>) {
	try {
		const obj: Record<string, StatsHistoryEntry[]> = {};
		for (const [id, entries] of history) {
			obj[id] = entries;
		}
		localStorage.setItem(STORAGE_KEY, JSON.stringify(obj));
	} catch {
		// quota blown, nothing to do
	}
}

class StatsHistoryStore {
	private _history = $state<Map<string, StatsHistoryEntry[]>>(
		loadFromStorage(),
	);

	private _saveTimer: ReturnType<typeof setTimeout> | null = null;
	private _dirty = false;

	get containerIds(): string[] {
		return [...this._history.keys()];
	}

	addEntry(containerId: string, stats: StatsHistoryEntry): void {
		const newHistory = new Map(this._history);
		const existing = newHistory.get(containerId) ?? [];

		const updated = [...existing, stats].slice(-MAX_ENTRIES);
		newHistory.set(containerId, updated);

		this._history = newHistory;
		this.scheduleSave();
	}

	getHistory(containerId: string): StatsHistoryEntry[] {
		return this._history.get(containerId) ?? [];
	}

	getHistoryRange(
		containerId: string,
		fromTs: number,
		toTs: number,
	): StatsHistoryEntry[] {
		const entries = this._history.get(containerId) ?? [];
		return entries.filter((e) => e.timestamp >= fromTs && e.timestamp <= toTs);
	}

	getLatest(containerId: string): StatsHistoryEntry | null {
		const entries = this._history.get(containerId);
		if (!entries || entries.length === 0) return null;
		return entries[entries.length - 1];
	}

	clearHistory(containerId: string): void {
		const newHistory = new Map(this._history);
		newHistory.delete(containerId);
		this._history = newHistory;
		this.scheduleSave();
	}

	clearAll(): void {
		this._history = new Map();
		try {
			localStorage.removeItem(STORAGE_KEY);
		} catch {}
	}

	private scheduleSave(): void {
		this._dirty = true;
		if (this._saveTimer) return;

		this._saveTimer = setTimeout(() => {
			this._saveTimer = null;
			if (this._dirty) {
				this._dirty = false;
				this.save();
			}
		}, SAVE_DEBOUNCE_MS);
	}

	private save(): void {
		saveToStorage(this._history);
	}

	/** Force an immediate save (e.g. before page unload). */
	flush(): void {
		if (this._saveTimer) {
			clearTimeout(this._saveTimer);
			this._saveTimer = null;
		}
		if (this._dirty) {
			this._dirty = false;
			this.save();
		}
	}
}

export const statsHistoryStore = new StatsHistoryStore();
