import {
	checkKubectl,
	deleteK8sResource,
	getK8sContexts,
	getK8sDeployments,
	getK8sNamespaces,
	getK8sPods,
	getK8sServices,
	restartK8sDeployment,
	scaleK8sDeployment,
	switchK8sContext,
} from "../services/k8s-commands";
import type {
	K8sContext,
	K8sDeployment,
	K8sNamespace,
	K8sPod,
	K8sService,
} from "../types/kubernetes";

class KubernetesStore {
	private _available = $state(false);
	private _contexts = $state<K8sContext[]>([]);
	private _namespaces = $state<K8sNamespace[]>([]);
	private _currentNamespace = $state("default");
	private _pods = $state<K8sPod[]>([]);
	private _deployments = $state<K8sDeployment[]>([]);
	private _services = $state<K8sService[]>([]);
	private _isLoading = $state(false);
	private _error = $state<string | null>(null);
	private _refreshInterval: ReturnType<typeof setInterval> | null = null;

	get available() {
		return this._available;
	}
	get contexts() {
		return this._contexts;
	}
	get namespaces() {
		return this._namespaces;
	}
	get currentNamespace() {
		return this._currentNamespace;
	}
	get pods() {
		return this._pods;
	}
	get deployments() {
		return this._deployments;
	}
	get services() {
		return this._services;
	}
	get isLoading() {
		return this._isLoading;
	}
	get error() {
		return this._error;
	}

	get currentContext(): K8sContext | undefined {
		return this._contexts.find((c) => c.is_current);
	}

	clearError() {
		this._error = null;
	}

	async checkAvailability() {
		try {
			this._available = await checkKubectl();
		} catch {
			this._available = false;
		}
		return this._available;
	}

	async loadContexts() {
		try {
			this._error = null;
			const contexts = await getK8sContexts();
			this._contexts = contexts;
			return contexts;
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to load contexts";
			this._error = msg;
			return [];
		}
	}

	async switchContext(name: string) {
		try {
			this._error = null;
			await switchK8sContext(name);
			await this.loadContexts();
			await this.loadNamespaces();
			this._currentNamespace = "default";
			await this.loadAllResources();
			return true;
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to switch context";
			this._error = msg;
			return false;
		}
	}

	async loadNamespaces() {
		try {
			this._error = null;
			const namespaces = await getK8sNamespaces();
			this._namespaces = namespaces;
			return namespaces;
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to load namespaces";
			this._error = msg;
			return [];
		}
	}

	setNamespace(namespace: string) {
		this._currentNamespace = namespace;
		this.loadAllResources();
	}

	async loadPods() {
		try {
			this._error = null;
			const pods = await getK8sPods(this._currentNamespace);
			this._pods = pods;
			return pods;
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to load pods";
			this._error = msg;
			return [];
		}
	}

	async loadDeployments() {
		try {
			this._error = null;
			const deployments = await getK8sDeployments(this._currentNamespace);
			this._deployments = deployments;
			return deployments;
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to load deployments";
			this._error = msg;
			return [];
		}
	}

	async loadServices() {
		try {
			this._error = null;
			const services = await getK8sServices(this._currentNamespace);
			this._services = services;
			return services;
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to load services";
			this._error = msg;
			return [];
		}
	}

	async loadAllResources() {
		this._isLoading = true;
		this._error = null;
		try {
			await Promise.all([
				this.loadPods(),
				this.loadDeployments(),
				this.loadServices(),
			]);
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to load resources";
			this._error = msg;
		} finally {
			this._isLoading = false;
		}
	}

	async scaleDeploy(name: string, replicas: number) {
		try {
			this._error = null;
			const result = await scaleK8sDeployment(
				this._currentNamespace,
				name,
				replicas,
			);
			await this.loadDeployments();
			return result;
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to scale deployment";
			this._error = msg;
			throw error;
		}
	}

	async restartDeploy(name: string) {
		try {
			this._error = null;
			const result = await restartK8sDeployment(this._currentNamespace, name);
			await this.loadDeployments();
			return result;
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to restart deployment";
			this._error = msg;
			throw error;
		}
	}

	async deleteResource(resourceType: string, name: string) {
		try {
			this._error = null;
			const result = await deleteK8sResource(
				this._currentNamespace,
				resourceType,
				name,
			);
			await this.loadAllResources();
			return result;
		} catch (error: any) {
			const msg =
				typeof error === "string"
					? error
					: error?.message || "Failed to delete resource";
			this._error = msg;
			throw error;
		}
	}

	startAutoRefresh(intervalMs = 10000) {
		this.stopAutoRefresh();
		this._refreshInterval = setInterval(() => {
			this.loadAllResources();
		}, intervalMs);
	}

	stopAutoRefresh() {
		if (this._refreshInterval) {
			clearInterval(this._refreshInterval);
			this._refreshInterval = null;
		}
	}

	cleanup() {
		this.stopAutoRefresh();
	}
}

export const kubernetesStore = new KubernetesStore();
