import {
	type HelmChart,
	type HelmRelease,
	type HelmRepo,
	addHelmRepo,
	checkHelm,
	getHelmHistory,
	getHelmValues,
	installHelmChart,
	listHelmReleases,
	listHelmRepos,
	rollbackHelmRelease,
	searchHelmCharts,
	uninstallHelmRelease,
	updateHelmRepos,
	upgradeHelmRelease,
} from "../services/helm-commands";

class HelmStore {
	private _available = $state(false);
	private _releases = $state<HelmRelease[]>([]);
	private _repos = $state<HelmRepo[]>([]);
	private _searchResults = $state<HelmChart[]>([]);
	private _isLoading = $state(false);
	private _error = $state<string | null>(null);

	get available() {
		return this._available;
	}
	get releases() {
		return this._releases;
	}
	get repos() {
		return this._repos;
	}
	get searchResults() {
		return this._searchResults;
	}
	get isLoading() {
		return this._isLoading;
	}
	get error() {
		return this._error;
	}

	clearError() {
		this._error = null;
	}

	async checkAvailability() {
		try {
			this._available = await checkHelm();
		} catch {
			this._available = false;
		}
		return this._available;
	}

	async loadReleases(namespace?: string) {
		this._isLoading = true;
		this._error = null;
		try {
			this._releases = await listHelmReleases(namespace);
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to load releases";
			this._releases = [];
		} finally {
			this._isLoading = false;
		}
	}

	async loadRepos() {
		this._error = null;
		try {
			this._repos = await listHelmRepos();
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to load repos";
			this._repos = [];
		}
	}

	async install(
		releaseName: string,
		chart: string,
		namespace: string,
		values?: string,
		setValues?: string[],
	) {
		this._error = null;
		try {
			const result = await installHelmChart(
				releaseName,
				chart,
				namespace,
				values,
				setValues,
			);
			await this.loadReleases();
			return result;
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to install chart";
			throw error;
		}
	}

	async upgrade(
		releaseName: string,
		chart: string,
		namespace: string,
		values?: string,
	) {
		this._error = null;
		try {
			const result = await upgradeHelmRelease(
				releaseName,
				chart,
				namespace,
				values,
			);
			await this.loadReleases();
			return result;
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to upgrade release";
			throw error;
		}
	}

	async uninstall(releaseName: string, namespace: string) {
		this._error = null;
		try {
			const result = await uninstallHelmRelease(releaseName, namespace);
			await this.loadReleases();
			return result;
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to uninstall release";
			throw error;
		}
	}

	async rollback(releaseName: string, revision: string, namespace: string) {
		this._error = null;
		try {
			const result = await rollbackHelmRelease(
				releaseName,
				revision,
				namespace,
			);
			await this.loadReleases();
			return result;
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to rollback release";
			throw error;
		}
	}

	async searchCharts(keyword: string) {
		this._error = null;
		try {
			this._searchResults = await searchHelmCharts(keyword);
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to search charts";
			this._searchResults = [];
		}
	}

	async addRepo(name: string, url: string) {
		this._error = null;
		try {
			const result = await addHelmRepo(name, url);
			await this.loadRepos();
			return result;
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to add repo";
			throw error;
		}
	}

	async updateRepos() {
		this._error = null;
		try {
			const result = await updateHelmRepos();
			await this.loadRepos();
			return result;
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to update repos";
			throw error;
		}
	}

	async getValues(releaseName: string, namespace: string) {
		this._error = null;
		try {
			return await getHelmValues(releaseName, namespace);
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to get values";
			throw error;
		}
	}

	async getHistory(releaseName: string, namespace: string) {
		this._error = null;
		try {
			return await getHelmHistory(releaseName, namespace);
		} catch (error: any) {
			this._error =
				typeof error === "string"
					? error
					: error?.message || "Failed to get history";
			throw error;
		}
	}
}

export const helmStore = new HelmStore();
