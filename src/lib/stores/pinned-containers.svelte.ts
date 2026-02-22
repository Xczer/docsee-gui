const STORAGE_KEY = "docsee-pinned-containers";

class PinnedContainersStore {
	private _pinnedIds = $state<Set<string>>(new Set());

	constructor() {
		this.load();
	}

	get pinnedIds(): Set<string> {
		return this._pinnedIds;
	}

	isPinned(id: string): boolean {
		return this._pinnedIds.has(id);
	}

	togglePin(id: string): void {
		if (this._pinnedIds.has(id)) {
			this.unpin(id);
		} else {
			this.pin(id);
		}
	}

	pin(id: string): void {
		if (!this._pinnedIds.has(id)) {
			const next = new Set(this._pinnedIds);
			next.add(id);
			this._pinnedIds = next;
			this.save();
		}
	}

	unpin(id: string): void {
		if (this._pinnedIds.has(id)) {
			const next = new Set(this._pinnedIds);
			next.delete(id);
			this._pinnedIds = next;
			this.save();
		}
	}

	sortWithPinnedFirst<T extends { id: string }>(items: T[]): T[] {
		return [...items].sort((a, b) => {
			const aPinned = this._pinnedIds.has(a.id);
			const bPinned = this._pinnedIds.has(b.id);
			if (aPinned && !bPinned) return -1;
			if (!aPinned && bPinned) return 1;
			return 0;
		});
	}

	private save(): void {
		try {
			const data = Array.from(this._pinnedIds);
			localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
		} catch (e) {
			console.error("Failed to save pinned containers:", e);
		}
	}

	private load(): void {
		try {
			const raw = localStorage.getItem(STORAGE_KEY);
			if (raw) {
				const data: string[] = JSON.parse(raw);
				this._pinnedIds = new Set(data);
			}
		} catch (e) {
			console.error("Failed to load pinned containers:", e);
		}
	}
}

export const pinnedContainersStore = new PinnedContainersStore();
