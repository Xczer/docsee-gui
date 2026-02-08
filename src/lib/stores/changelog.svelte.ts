export interface ChangelogEntry {
	id: string;
	containerId: string;
	containerName: string;
	timestamp: number;
	type:
		| "created"
		| "started"
		| "stopped"
		| "restarted"
		| "config_changed"
		| "image_updated"
		| "removed";
	details: string;
	snapshot?: Record<string, any>;
}

const STORAGE_KEY = "docsee-container-changelog";
const MAX_ENTRIES = 1000;

function generateId(): string {
	return Date.now().toString(36) + Math.random().toString(36).substring(2, 8);
}

function loadFromStorage(): ChangelogEntry[] {
	try {
		const raw = localStorage.getItem(STORAGE_KEY);
		if (!raw) return [];
		return JSON.parse(raw);
	} catch {
		return [];
	}
}

function saveToStorage(entries: ChangelogEntry[]) {
	try {
		localStorage.setItem(STORAGE_KEY, JSON.stringify(entries));
	} catch {
		// quota full or private mode, nothing we can do here
	}
}

class ChangelogStore {
	private _entries = $state<ChangelogEntry[]>([]);

	constructor() {
		this._entries = loadFromStorage();
	}

	get entries() {
		return this._entries;
	}

	get totalCount() {
		return this._entries.length;
	}

	addEntry(
		containerId: string,
		containerName: string,
		type: ChangelogEntry["type"],
		details: string,
		snapshot?: Record<string, any>,
	) {
		const entry: ChangelogEntry = {
			id: generateId(),
			containerId,
			containerName,
			timestamp: Date.now(),
			type,
			details,
			snapshot,
		};

		// newest first so the UI doesnt have to re-sort
		const updated = [entry, ...this._entries];

		if (updated.length > MAX_ENTRIES) {
			updated.length = MAX_ENTRIES;
		}

		this._entries = updated;
		saveToStorage(this._entries);

		return entry;
	}

	getEntriesForContainer(containerId: string): ChangelogEntry[] {
		return this._entries.filter((e) => e.containerId === containerId);
	}

	getEntriesByType(type: ChangelogEntry["type"]): ChangelogEntry[] {
		return this._entries.filter((e) => e.type === type);
	}

	getRecentEntries(limit = 50): ChangelogEntry[] {
		return this._entries.slice(0, limit);
	}

	clearContainer(containerId: string) {
		this._entries = this._entries.filter((e) => e.containerId !== containerId);
		saveToStorage(this._entries);
	}

	clearAll() {
		this._entries = [];
		saveToStorage(this._entries);
	}

	get containerIds(): string[] {
		const ids = new Set<string>();
		for (const entry of this._entries) {
			ids.add(entry.containerId);
		}
		return Array.from(ids);
	}

	// entries are already newest-first so find() gives the latest
	getLatestEntry(containerId: string): ChangelogEntry | undefined {
		return this._entries.find((e) => e.containerId === containerId);
	}

	getTypeCounts(containerId?: string): Record<string, number> {
		const entries = containerId
			? this.getEntriesForContainer(containerId)
			: this._entries;

		const counts: Record<string, number> = {};
		for (const entry of entries) {
			counts[entry.type] = (counts[entry.type] || 0) + 1;
		}
		return counts;
	}
}

export const changelogStore = new ChangelogStore();
