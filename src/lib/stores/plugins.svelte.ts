export interface PluginWidgetConfig {
	title: string;
	size: "small" | "medium" | "large";
	refreshInterval?: number;
	dataSource:
		| { type: "url"; url: string }
		| { type: "command"; command: string };
	displayType: "text" | "number" | "chart" | "list";
}

export interface PluginActionConfig {
	label: string;
	icon?: string;
	command: string;
	target: "container" | "image" | "global";
}

export interface Plugin {
	id: string;
	name: string;
	version: string;
	description: string;
	author: string;
	enabled: boolean;
	builtin: boolean;
	type: "widget" | "action" | "integration";
	widgetConfig?: PluginWidgetConfig;
	actionConfig?: PluginActionConfig;
}

const STORAGE_KEY = "docsee-plugins";

function generateId(): string {
	return crypto.randomUUID
		? crypto.randomUUID()
		: `plugin-${Date.now()}-${Math.random().toString(36).slice(2, 11)}`;
}

const BUILTIN_PLUGINS: Omit<Plugin, "id">[] = [
	{
		name: "Docker Disk Monitor",
		version: "1.0.0",
		description:
			"Dashboard widget that shows Docker disk usage breakdown including images, containers, volumes, and build cache sizes.",
		author: "DocSee",
		enabled: true,
		builtin: true,
		type: "widget",
		widgetConfig: {
			title: "Docker Disk Usage",
			size: "medium",
			refreshInterval: 30000,
			dataSource: {
				type: "command",
				command:
					'docker system df --format "{{.Type}}\t{{.Size}}\t{{.Reclaimable}}"',
			},
			displayType: "list",
		},
	},
	{
		name: "Container Health Summary",
		version: "1.0.0",
		description:
			"Shows a summary of health check results across all running containers, highlighting unhealthy and degraded containers.",
		author: "DocSee",
		enabled: true,
		builtin: true,
		type: "widget",
		widgetConfig: {
			title: "Container Health",
			size: "medium",
			refreshInterval: 15000,
			dataSource: {
				type: "command",
				command:
					'docker ps --format "{{.Names}}\t{{.Status}}" --filter "status=running"',
			},
			displayType: "list",
		},
	},
	{
		name: "Quick Cleanup",
		version: "1.0.0",
		description:
			"One-click action to remove unused Docker data including stopped containers, dangling images, and unused networks.",
		author: "DocSee",
		enabled: true,
		builtin: true,
		type: "action",
		actionConfig: {
			label: "Quick Cleanup",
			icon: "Trash2",
			command: "docker system prune -f",
			target: "global",
		},
	},
];

class PluginsStore {
	private _plugins = $state<Plugin[]>([]);
	private _isLoading = $state(false);

	constructor() {
		this.load();
	}

	get plugins(): Plugin[] {
		return this._plugins;
	}

	get isLoading(): boolean {
		return this._isLoading;
	}

	get enabledPlugins(): Plugin[] {
		return this._plugins.filter((p) => p.enabled);
	}

	get widgetPlugins(): Plugin[] {
		return this._plugins.filter(
			(p) => p.type === "widget" && p.enabled && p.widgetConfig,
		);
	}

	get actionPlugins(): Plugin[] {
		return this._plugins.filter(
			(p) => p.type === "action" && p.enabled && p.actionConfig,
		);
	}

	get builtinPlugins(): Plugin[] {
		return this._plugins.filter((p) => p.builtin);
	}

	get customPlugins(): Plugin[] {
		return this._plugins.filter((p) => !p.builtin);
	}

	addPlugin(plugin: Omit<Plugin, "id">): string {
		const id = generateId();
		const newPlugin: Plugin = { ...plugin, id };
		this._plugins = [...this._plugins, newPlugin];
		this.save();
		return id;
	}

	removePlugin(id: string): void {
		const plugin = this._plugins.find((p) => p.id === id);
		if (plugin?.builtin) {
			throw new Error("Cannot remove built-in plugins");
		}
		this._plugins = this._plugins.filter((p) => p.id !== id);
		this.save();
	}

	togglePlugin(id: string): void {
		const plugin = this._plugins.find((p) => p.id === id);
		if (!plugin) return;
		plugin.enabled = !plugin.enabled;
		this._plugins = [...this._plugins];
		this.save();
	}

	updatePlugin(id: string, updates: Partial<Plugin>): void {
		const idx = this._plugins.findIndex((p) => p.id === id);
		if (idx === -1) return;
		this._plugins[idx] = { ...this._plugins[idx], ...updates, id };
		this._plugins = [...this._plugins];
		this.save();
	}

	getPlugin(id: string): Plugin | undefined {
		return this._plugins.find((p) => p.id === id);
	}

	loadBuiltinPlugins(): void {
		// match on name so we dont dupe builtins on every load
		const existingNames = new Set(
			this._plugins.filter((p) => p.builtin).map((p) => p.name),
		);
		let added = false;

		for (const bp of BUILTIN_PLUGINS) {
			if (!existingNames.has(bp.name)) {
				const id = generateId();
				this._plugins = [...this._plugins, { ...bp, id }];
				added = true;
			}
		}

		if (added) {
			this.save();
		}
	}

	private save(): void {
		try {
			localStorage.setItem(STORAGE_KEY, JSON.stringify(this._plugins));
		} catch (e) {
			console.error("Failed to save plugins:", e);
		}
	}

	private load(): void {
		try {
			const raw = localStorage.getItem(STORAGE_KEY);
			if (raw) {
				this._plugins = JSON.parse(raw);
			}
			this.loadBuiltinPlugins();
		} catch (e) {
			console.error("Failed to load plugins:", e);
			// bad data, reset and re-seed builtins
			this._plugins = [];
			this.loadBuiltinPlugins();
		}
	}
}

export const pluginsStore = new PluginsStore();
