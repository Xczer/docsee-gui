import {
	deployStack,
	getSwarmInfo,
	listStacks,
	listSwarmNodes,
	listSwarmServices,
	removeStack,
	scaleService,
} from "../services/swarm-commands";
import type {
	SwarmInfo,
	SwarmNode,
	SwarmService,
	SwarmStack,
} from "../types/swarm";

class SwarmStore {
	private _active = $state(false);
	private _info = $state<SwarmInfo | null>(null);
	private _nodes = $state<SwarmNode[]>([]);
	private _services = $state<SwarmService[]>([]);
	private _stacks = $state<SwarmStack[]>([]);
	private _isLoading = $state(false);
	private _error = $state<string | null>(null);

	get active() {
		return this._active;
	}

	get info() {
		return this._info;
	}

	get nodes() {
		return this._nodes;
	}

	get services() {
		return this._services;
	}

	get stacks() {
		return this._stacks;
	}

	get isLoading() {
		return this._isLoading;
	}

	get error() {
		return this._error;
	}

	async checkSwarmActive(): Promise<boolean> {
		try {
			const info = await getSwarmInfo();
			this._info = info;
			this._active = true;
			this._error = null;
			return true;
		} catch (err: any) {
			this._active = false;
			this._info = null;
			this._error = null; // swarm just not init'd, dont treat as error
			return false;
		}
	}

	async loadNodes() {
		try {
			this._isLoading = true;
			this._error = null;
			this._nodes = await listSwarmNodes();
		} catch (err: any) {
			console.error("Failed to load swarm nodes:", err);
			this._error =
				typeof err === "string" ? err : err?.message || "Failed to load nodes";
		} finally {
			this._isLoading = false;
		}
	}

	async loadServices() {
		try {
			this._isLoading = true;
			this._error = null;
			this._services = await listSwarmServices();
		} catch (err: any) {
			console.error("Failed to load swarm services:", err);
			this._error =
				typeof err === "string"
					? err
					: err?.message || "Failed to load services";
		} finally {
			this._isLoading = false;
		}
	}

	async loadStacks() {
		try {
			this._isLoading = true;
			this._error = null;
			this._stacks = await listStacks();
		} catch (err: any) {
			console.error("Failed to load stacks:", err);
			this._error =
				typeof err === "string" ? err : err?.message || "Failed to load stacks";
		} finally {
			this._isLoading = false;
		}
	}

	async loadAll() {
		this._isLoading = true;
		this._error = null;
		try {
			const isActive = await this.checkSwarmActive();
			if (isActive) {
				await Promise.all([
					this.loadNodes(),
					this.loadServices(),
					this.loadStacks(),
				]);
			}
		} catch (err: any) {
			console.error("Failed to load swarm data:", err);
			this._error =
				typeof err === "string"
					? err
					: err?.message || "Failed to load swarm data";
		} finally {
			this._isLoading = false;
		}
	}

	async scaleService(id: string, replicas: number): Promise<void> {
		await scaleService(id, replicas);
		await this.loadServices();
	}

	async deployStack(composePath: string, stackName: string): Promise<string> {
		const result = await deployStack(composePath, stackName);
		await this.loadStacks();
		await this.loadServices();
		return result;
	}

	async removeStack(stackName: string): Promise<string> {
		const result = await removeStack(stackName);
		await this.loadStacks();
		await this.loadServices();
		return result;
	}
}

export const swarmStore = new SwarmStore();
