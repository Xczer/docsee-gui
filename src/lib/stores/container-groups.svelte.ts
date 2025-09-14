import type { ContainerGroup } from "$lib/types/container-group";

const STORAGE_KEY = "docsee-container-groups";

class ContainerGroupsStore {
	private _groups = $state<ContainerGroup[]>([]);

	constructor() {
		this.load();
	}

	get groups(): ContainerGroup[] {
		return this._groups;
	}

	addGroup(name: string, color: string): string {
		const id = Date.now().toString(36) + Math.random().toString(36).slice(2, 8);
		const group: ContainerGroup = { id, name, color, containerIds: [] };
		this._groups = [...this._groups, group];
		this.save();
		return id;
	}

	removeGroup(id: string): void {
		this._groups = this._groups.filter((g) => g.id !== id);
		this.save();
	}

	updateGroup(id: string, updates: Partial<Omit<ContainerGroup, "id">>): void {
		this._groups = this._groups.map((g) =>
			g.id === id ? { ...g, ...updates } : g,
		);
		this.save();
	}

	addContainerToGroup(groupId: string, containerId: string): void {
		this._groups = this._groups.map((g) => {
			if (g.id === groupId && !g.containerIds.includes(containerId)) {
				return { ...g, containerIds: [...g.containerIds, containerId] };
			}
			return g;
		});
		this.save();
	}

	removeContainerFromGroup(groupId: string, containerId: string): void {
		this._groups = this._groups.map((g) => {
			if (g.id === groupId) {
				return {
					...g,
					containerIds: g.containerIds.filter((cid) => cid !== containerId),
				};
			}
			return g;
		});
		this.save();
	}

	getGroupsForContainer(containerId: string): ContainerGroup[] {
		return this._groups.filter((g) => g.containerIds.includes(containerId));
	}

	getGroup(id: string): ContainerGroup | undefined {
		return this._groups.find((g) => g.id === id);
	}

	private save(): void {
		try {
			localStorage.setItem(STORAGE_KEY, JSON.stringify(this._groups));
		} catch (e) {
			console.error("Failed to save container groups:", e);
		}
	}

	private load(): void {
		try {
			const raw = localStorage.getItem(STORAGE_KEY);
			if (raw) {
				const data: ContainerGroup[] = JSON.parse(raw);
				this._groups = data;
			}
		} catch (e) {
			console.error("Failed to load container groups:", e);
		}
	}
}

export const containerGroupsStore = new ContainerGroupsStore();
