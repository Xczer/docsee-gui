// remembers exec commands people run so they dont have to retype

export interface SavedCommand {
	id: string;
	command: string;
	label?: string;
	lastUsed: number;
	useCount: number;
}

interface PersistedData {
	history: Record<string, SavedCommand[]>;
	globalCommands: SavedCommand[];
}

function generateId(): string {
	return `cmd_${Date.now()}_${Math.random().toString(36).substring(2, 9)}`;
}

const STORAGE_KEY = "docsee-exec-history";

class ExecHistoryStore {
	private _history = $state<Map<string, SavedCommand[]>>(new Map());
	private _globalCommands = $state<SavedCommand[]>([]);

	constructor() {
		this.load();
	}

	get globalCommands(): SavedCommand[] {
		return this._globalCommands;
	}

	addCommand(containerId: string, command: string, label?: string): void {
		const existing = this._history.get(containerId) ?? [];
		const found = existing.find((c) => c.command === command);

		if (found) {
			found.lastUsed = Date.now();
			found.useCount += 1;
			if (label) found.label = label;
		} else {
			existing.push({
				id: generateId(),
				command,
				label,
				lastUsed: Date.now(),
				useCount: 1,
			});
		}

		this._history.set(containerId, [...existing]);
		this.save();
	}

	removeCommand(containerId: string, commandId: string): void {
		const existing = this._history.get(containerId);
		if (!existing) return;

		this._history.set(
			containerId,
			existing.filter((c) => c.id !== commandId),
		);
		this.save();
	}

	getCommandsForContainer(containerId: string): SavedCommand[] {
		const containerCmds = this._history.get(containerId) ?? [];
		const globalCmds = this._globalCommands;

		// container ones win over globals with the same command text
		const seen = new Set(containerCmds.map((c) => c.command));
		const merged = [...containerCmds];

		for (const g of globalCmds) {
			if (!seen.has(g.command)) {
				merged.push(g);
				seen.add(g.command);
			}
		}

		return merged.sort((a, b) => b.lastUsed - a.lastUsed);
	}

	addGlobalCommand(command: string, label?: string): void {
		const found = this._globalCommands.find((c) => c.command === command);

		if (found) {
			found.lastUsed = Date.now();
			found.useCount += 1;
			if (label) found.label = label;
			this._globalCommands = [...this._globalCommands];
		} else {
			this._globalCommands = [
				...this._globalCommands,
				{
					id: generateId(),
					command,
					label,
					lastUsed: Date.now(),
					useCount: 1,
				},
			];
		}

		this.save();
	}

	removeGlobalCommand(commandId: string): void {
		this._globalCommands = this._globalCommands.filter(
			(c) => c.id !== commandId,
		);
		this.save();
	}

	getRecentCommands(limit = 20): SavedCommand[] {
		const all: SavedCommand[] = [];

		for (const cmds of this._history.values()) {
			all.push(...cmds);
		}

		all.push(...this._globalCommands);

		// same command can exist per-container and global, keep the freshest
		const byCommand = new Map<string, SavedCommand>();
		for (const cmd of all) {
			const existing = byCommand.get(cmd.command);
			if (!existing || cmd.lastUsed > existing.lastUsed) {
				byCommand.set(cmd.command, cmd);
			}
		}

		return Array.from(byCommand.values())
			.sort((a, b) => b.lastUsed - a.lastUsed)
			.slice(0, limit);
	}

	private save(): void {
		try {
			const data: PersistedData = {
				history: Object.fromEntries(this._history),
				globalCommands: this._globalCommands,
			};
			localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
		} catch (e) {
			console.error("Failed to save exec history:", e);
		}
	}

	private load(): void {
		try {
			const raw = localStorage.getItem(STORAGE_KEY);
			if (!raw) return;

			const data: PersistedData = JSON.parse(raw);

			if (data.history) {
				this._history = new Map(Object.entries(data.history));
			}
			if (data.globalCommands) {
				this._globalCommands = data.globalCommands;
			}
		} catch (e) {
			console.error("Failed to load exec history:", e);
		}
	}
}

export const execHistoryStore = new ExecHistoryStore();
