<script lang="ts">
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import { helmStore } from "$lib/stores/helm.svelte";
import {
	AlertTriangle,
	ArrowUpCircle,
	Database,
	Download,
	FileText,
	Package,
	Plus,
	RefreshCw,
	RotateCcw,
	Search,
	Trash2,
} from "lucide-svelte";
import { onDestroy, onMount } from "svelte";
import { toast } from "svelte-sonner";

let activeTab = $state<"releases" | "repos" | "install">("releases");

// add repo form
let newRepoName = $state("");
let newRepoUrl = $state("");
let addingRepo = $state(false);

// install form
let searchKeyword = $state("");
let searching = $state(false);
let installReleaseName = $state("");
let installChart = $state("");
let installNamespace = $state("default");
let installValues = $state("");
let installing = $state(false);

let valuesDialogOpen = $state(false);
let valuesContent = $state("");
let valuesReleaseName = $state("");

let historyDialogOpen = $state(false);
let historyContent = $state("");
let historyReleaseName = $state("");

let rollbackDialogOpen = $state(false);
let rollbackReleaseName = $state("");
let rollbackNamespace = $state("");
let rollbackRevision = $state("");

let upgradeDialogOpen = $state(false);
let upgradeReleaseName = $state("");
let upgradeChart = $state("");
let upgradeNamespace = $state("");
let upgradeValues = $state("");
let upgrading = $state(false);

let refreshing = $state(false);

async function init() {
	await helmStore.checkAvailability();
	if (helmStore.available) {
		await Promise.all([helmStore.loadReleases(), helmStore.loadRepos()]);
	}
}

onMount(() => {
	init();
});

async function refresh() {
	refreshing = true;
	try {
		await Promise.all([helmStore.loadReleases(), helmStore.loadRepos()]);
	} finally {
		refreshing = false;
	}
}

async function handleAddRepo() {
	if (!newRepoName.trim() || !newRepoUrl.trim()) return;
	addingRepo = true;
	try {
		await helmStore.addRepo(newRepoName.trim(), newRepoUrl.trim());
		toast.success(`Repository "${newRepoName}" added successfully`);
		newRepoName = "";
		newRepoUrl = "";
	} catch (err: any) {
		toast.error(
			`Failed to add repo: ${typeof err === "string" ? err : err?.message || "Unknown error"}`,
		);
	} finally {
		addingRepo = false;
	}
}

async function handleUpdateRepos() {
	try {
		await helmStore.updateRepos();
		toast.success("Repositories updated");
	} catch (err: any) {
		toast.error(
			`Failed to update repos: ${typeof err === "string" ? err : err?.message || "Unknown error"}`,
		);
	}
}

async function handleSearch() {
	if (!searchKeyword.trim()) return;
	searching = true;
	try {
		await helmStore.searchCharts(searchKeyword.trim());
	} finally {
		searching = false;
	}
}

async function handleInstall() {
	if (!installReleaseName.trim() || !installChart.trim()) return;
	installing = true;
	try {
		const values = installValues.trim() || undefined;
		await helmStore.install(
			installReleaseName.trim(),
			installChart.trim(),
			installNamespace.trim() || "default",
			values,
		);
		toast.success(
			`Chart "${installChart}" installed as "${installReleaseName}"`,
		);
		installReleaseName = "";
		installChart = "";
		installNamespace = "default";
		installValues = "";
		activeTab = "releases";
	} catch (err: any) {
		toast.error(
			`Install failed: ${typeof err === "string" ? err : err?.message || "Unknown error"}`,
		);
	} finally {
		installing = false;
	}
}

async function handleUninstall(name: string, namespace: string) {
	try {
		await helmStore.uninstall(name, namespace);
		toast.success(`Release "${name}" uninstalled`);
	} catch (err: any) {
		toast.error(
			`Uninstall failed: ${typeof err === "string" ? err : err?.message || "Unknown error"}`,
		);
	}
}

async function showValues(name: string, namespace: string) {
	try {
		valuesContent = await helmStore.getValues(name, namespace);
		valuesReleaseName = name;
		valuesDialogOpen = true;
	} catch (err: any) {
		toast.error(
			`Failed to get values: ${typeof err === "string" ? err : err?.message || "Unknown error"}`,
		);
	}
}

async function showHistory(name: string, namespace: string) {
	try {
		historyContent = await helmStore.getHistory(name, namespace);
		historyReleaseName = name;
		historyDialogOpen = true;
	} catch (err: any) {
		toast.error(
			`Failed to get history: ${typeof err === "string" ? err : err?.message || "Unknown error"}`,
		);
	}
}

function openRollback(name: string, namespace: string) {
	rollbackReleaseName = name;
	rollbackNamespace = namespace;
	rollbackRevision = "";
	rollbackDialogOpen = true;
}

async function handleRollback() {
	if (!rollbackRevision.trim()) return;
	try {
		await helmStore.rollback(
			rollbackReleaseName,
			rollbackRevision.trim(),
			rollbackNamespace,
		);
		toast.success(
			`Release "${rollbackReleaseName}" rolled back to revision ${rollbackRevision}`,
		);
		rollbackDialogOpen = false;
	} catch (err: any) {
		toast.error(
			`Rollback failed: ${typeof err === "string" ? err : err?.message || "Unknown error"}`,
		);
	}
}

function openUpgrade(name: string, chart: string, namespace: string) {
	upgradeReleaseName = name;
	upgradeChart = chart;
	upgradeNamespace = namespace;
	upgradeValues = "";
	upgradeDialogOpen = true;
}

async function handleUpgrade() {
	if (!upgradeChart.trim()) return;
	upgrading = true;
	try {
		const values = upgradeValues.trim() || undefined;
		await helmStore.upgrade(
			upgradeReleaseName,
			upgradeChart.trim(),
			upgradeNamespace,
			values,
		);
		toast.success(`Release "${upgradeReleaseName}" upgraded`);
		upgradeDialogOpen = false;
	} catch (err: any) {
		toast.error(
			`Upgrade failed: ${typeof err === "string" ? err : err?.message || "Unknown error"}`,
		);
	} finally {
		upgrading = false;
	}
}

function selectChartForInstall(chartName: string) {
	installChart = chartName;
	activeTab = "install";
}

function statusColor(status: string): string {
	switch (status.toLowerCase()) {
		case "deployed":
			return "bg-green-500/10 text-green-600";
		case "failed":
			return "bg-red-500/10 text-red-600";
		case "pending-install":
		case "pending-upgrade":
		case "pending-rollback":
			return "bg-yellow-500/10 text-yellow-600";
		case "superseded":
			return "bg-gray-500/10 text-gray-600";
		case "uninstalling":
			return "bg-orange-500/10 text-orange-600";
		default:
			return "bg-muted text-muted-foreground";
	}
}
</script>

<div class="space-y-6">
  <div class="flex items-center justify-between">
    <div>
      <h1 class="text-3xl font-bold tracking-tight">Helm</h1>
      <p class="text-muted-foreground mt-1">Manage Helm charts and releases</p>
    </div>
    <div class="flex items-center gap-2">
      {#if helmStore.available}
        <Button
          variant="outline"
          size="sm"
          onclick={refresh}
          disabled={refreshing}
        >
          <RefreshCw class="h-4 w-4 mr-2 {refreshing ? 'animate-spin' : ''}" />
          Refresh
        </Button>
      {/if}
    </div>
  </div>

  {#if !helmStore.available && !helmStore.isLoading}
    <div class="rounded-lg border border-yellow-500/30 bg-yellow-500/5 p-6 text-center">
      <AlertTriangle class="h-12 w-12 text-yellow-500 mx-auto mb-3" />
      <h3 class="text-lg font-semibold mb-1">Helm Not Found</h3>
      <p class="text-muted-foreground text-sm">
        Helm CLI is not installed or not in PATH. Install Helm to manage charts and releases.
      </p>
      <Button
        variant="outline"
        size="sm"
        class="mt-4"
        onclick={() => helmStore.checkAvailability()}
      >
        Retry Detection
      </Button>
    </div>
  {/if}

  {#if helmStore.available}
    {#if helmStore.error}
      <div class="rounded-lg border border-red-500/30 bg-red-500/5 p-3 text-sm text-red-600">
        {helmStore.error}
        <Button variant="ghost" size="sm" onclick={() => helmStore.clearError()} class="ml-2">Dismiss</Button>
      </div>
    {/if}

    <div class="flex border-b">
      <button
        class="px-4 py-2 text-sm font-medium border-b-2 transition-colors {activeTab === 'releases'
          ? 'border-primary text-foreground'
          : 'border-transparent text-muted-foreground hover:text-foreground'}"
        onclick={() => (activeTab = "releases")}
      >
        <Package class="h-4 w-4 inline mr-1" />
        Releases ({helmStore.releases.length})
      </button>
      <button
        class="px-4 py-2 text-sm font-medium border-b-2 transition-colors {activeTab === 'repos'
          ? 'border-primary text-foreground'
          : 'border-transparent text-muted-foreground hover:text-foreground'}"
        onclick={() => (activeTab = "repos")}
      >
        <Database class="h-4 w-4 inline mr-1" />
        Repositories ({helmStore.repos.length})
      </button>
      <button
        class="px-4 py-2 text-sm font-medium border-b-2 transition-colors {activeTab === 'install'
          ? 'border-primary text-foreground'
          : 'border-transparent text-muted-foreground hover:text-foreground'}"
        onclick={() => (activeTab = "install")}
      >
        <Download class="h-4 w-4 inline mr-1" />
        Install
      </button>
    </div>

    {#if activeTab === "releases"}
      <div class="rounded-md border">
        {#if helmStore.isLoading}
          <div class="p-8 text-center text-muted-foreground">Loading releases...</div>
        {:else if helmStore.releases.length === 0}
          <div class="p-8 text-center text-muted-foreground">
            <Package class="h-10 w-10 mx-auto mb-2 opacity-50" />
            <p>No Helm releases found</p>
            <Button variant="outline" size="sm" class="mt-3" onclick={() => (activeTab = "install")}>
              Install a Chart
            </Button>
          </div>
        {:else}
          <div class="overflow-x-auto">
            <table class="w-full text-sm">
              <thead>
                <tr class="border-b bg-muted/50">
                  <th class="px-4 py-3 text-left font-medium">Name</th>
                  <th class="px-4 py-3 text-left font-medium">Namespace</th>
                  <th class="px-4 py-3 text-left font-medium">Status</th>
                  <th class="px-4 py-3 text-left font-medium">Chart</th>
                  <th class="px-4 py-3 text-left font-medium">App Version</th>
                  <th class="px-4 py-3 text-left font-medium">Revision</th>
                  <th class="px-4 py-3 text-right font-medium">Actions</th>
                </tr>
              </thead>
              <tbody>
                {#each helmStore.releases as release}
                  <tr class="border-b hover:bg-muted/30 transition-colors">
                    <td class="px-4 py-3 font-medium">{release.name}</td>
                    <td class="px-4 py-3">
                      <Badge variant="outline" class="text-xs">{release.namespace}</Badge>
                    </td>
                    <td class="px-4 py-3">
                      <span class="inline-flex items-center rounded-full px-2 py-0.5 text-xs font-medium {statusColor(release.status)}">
                        {release.status}
                      </span>
                    </td>
                    <td class="px-4 py-3 text-muted-foreground">{release.chart}</td>
                    <td class="px-4 py-3 text-muted-foreground">{release.app_version}</td>
                    <td class="px-4 py-3 text-muted-foreground">{release.revision}</td>
                    <td class="px-4 py-3 text-right">
                      <div class="flex items-center justify-end gap-1">
                        <Button
                          variant="ghost"
                          size="sm"
                          onclick={() => openUpgrade(release.name, release.chart, release.namespace)}
                          title="Upgrade"
                        >
                          <ArrowUpCircle class="h-4 w-4" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="sm"
                          onclick={() => openRollback(release.name, release.namespace)}
                          title="Rollback"
                        >
                          <RotateCcw class="h-4 w-4" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="sm"
                          onclick={() => showValues(release.name, release.namespace)}
                          title="Values"
                        >
                          <FileText class="h-4 w-4" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="sm"
                          onclick={() => showHistory(release.name, release.namespace)}
                          title="History"
                        >
                          <Search class="h-4 w-4" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="sm"
                          onclick={() => handleUninstall(release.name, release.namespace)}
                          title="Uninstall"
                          class="text-red-500 hover:text-red-600"
                        >
                          <Trash2 class="h-4 w-4" />
                        </Button>
                      </div>
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </div>
    {/if}

    {#if activeTab === "repos"}
      <div class="space-y-4">
        <div class="rounded-md border p-4">
          <h3 class="text-sm font-medium mb-3">Add Repository</h3>
          <div class="flex items-end gap-3">
            <div class="flex-1">
              <label for="repo-name" class="text-xs text-muted-foreground mb-1 block">Name</label>
              <input
                id="repo-name"
                type="text"
                bind:value={newRepoName}
                placeholder="e.g. bitnami"
                class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
              />
            </div>
            <div class="flex-[2]">
              <label for="repo-url" class="text-xs text-muted-foreground mb-1 block">URL</label>
              <input
                id="repo-url"
                type="text"
                bind:value={newRepoUrl}
                placeholder="e.g. https://charts.bitnami.com/bitnami"
                class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
              />
            </div>
            <Button
              size="sm"
              onclick={handleAddRepo}
              disabled={addingRepo || !newRepoName.trim() || !newRepoUrl.trim()}
            >
              <Plus class="h-4 w-4 mr-1" />
              {addingRepo ? "Adding..." : "Add"}
            </Button>
          </div>
        </div>

        <div class="flex items-center justify-between">
          <h3 class="text-sm font-medium">Configured Repositories</h3>
          <Button variant="outline" size="sm" onclick={handleUpdateRepos}>
            <RefreshCw class="h-4 w-4 mr-1" />
            Update All
          </Button>
        </div>

        <div class="rounded-md border">
          {#if helmStore.repos.length === 0}
            <div class="p-8 text-center text-muted-foreground">
              <Database class="h-10 w-10 mx-auto mb-2 opacity-50" />
              <p>No repositories configured</p>
            </div>
          {:else}
            <div class="divide-y">
              {#each helmStore.repos as repo}
                <div class="flex items-center justify-between px-4 py-3">
                  <div>
                    <p class="font-medium text-sm">{repo.name}</p>
                    <p class="text-xs text-muted-foreground">{repo.url}</p>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    {/if}

    {#if activeTab === "install"}
      <div class="space-y-4">
        <div class="rounded-md border p-4">
          <h3 class="text-sm font-medium mb-3">Search Charts</h3>
          <div class="flex gap-3">
            <input
              type="text"
              bind:value={searchKeyword}
              placeholder="Search for charts..."
              class="flex-1 h-9 rounded-md border border-input bg-background px-3 text-sm"
              onkeydown={(e) => { if (e.key === 'Enter') handleSearch(); }}
            />
            <Button size="sm" onclick={handleSearch} disabled={searching || !searchKeyword.trim()}>
              <Search class="h-4 w-4 mr-1" />
              {searching ? "Searching..." : "Search"}
            </Button>
          </div>

          {#if helmStore.searchResults.length > 0}
            <div class="mt-3 max-h-60 overflow-y-auto rounded border divide-y">
              {#each helmStore.searchResults as chart}
                <div class="flex items-center justify-between px-3 py-2 hover:bg-muted/30">
                  <div class="flex-1 min-w-0">
                    <p class="text-sm font-medium truncate">{chart.name}</p>
                    <p class="text-xs text-muted-foreground truncate">{chart.description}</p>
                    <div class="flex gap-2 mt-1">
                      <Badge variant="outline" class="text-xs">v{chart.version}</Badge>
                      {#if chart.app_version}
                        <Badge variant="secondary" class="text-xs">App: {chart.app_version}</Badge>
                      {/if}
                    </div>
                  </div>
                  <Button
                    variant="ghost"
                    size="sm"
                    onclick={() => selectChartForInstall(chart.name)}
                  >
                    Select
                  </Button>
                </div>
              {/each}
            </div>
          {/if}
        </div>

        <div class="rounded-md border p-4">
          <h3 class="text-sm font-medium mb-3">Install Chart</h3>
          <div class="grid grid-cols-1 md:grid-cols-3 gap-3 mb-3">
            <div>
              <label for="install-release" class="text-xs text-muted-foreground mb-1 block">Release Name</label>
              <input
                id="install-release"
                type="text"
                bind:value={installReleaseName}
                placeholder="my-release"
                class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
              />
            </div>
            <div>
              <label for="install-chart" class="text-xs text-muted-foreground mb-1 block">Chart</label>
              <input
                id="install-chart"
                type="text"
                bind:value={installChart}
                placeholder="repo/chart-name"
                class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
              />
            </div>
            <div>
              <label for="install-ns" class="text-xs text-muted-foreground mb-1 block">Namespace</label>
              <input
                id="install-ns"
                type="text"
                bind:value={installNamespace}
                placeholder="default"
                class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
              />
            </div>
          </div>
          <div class="mb-3">
            <label for="install-values" class="text-xs text-muted-foreground mb-1 block">Values (YAML, optional)</label>
            <textarea
              id="install-values"
              bind:value={installValues}
              placeholder="# Override values here&#10;replicaCount: 2&#10;service:&#10;  type: LoadBalancer"
              rows="6"
              class="w-full rounded-md border border-input bg-background px-3 py-2 text-sm font-mono"
            ></textarea>
          </div>
          <Button
            onclick={handleInstall}
            disabled={installing || !installReleaseName.trim() || !installChart.trim()}
          >
            <Download class="h-4 w-4 mr-2" />
            {installing ? "Installing..." : "Install"}
          </Button>
        </div>
      </div>
    {/if}
  {/if}
</div>

{#if valuesDialogOpen}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/50" role="dialog">
    <div class="bg-background rounded-lg border shadow-lg w-full max-w-2xl max-h-[80vh] flex flex-col">
      <div class="flex items-center justify-between px-4 py-3 border-b">
        <h3 class="font-medium">Values - {valuesReleaseName}</h3>
        <Button variant="ghost" size="sm" onclick={() => (valuesDialogOpen = false)}>Close</Button>
      </div>
      <div class="flex-1 overflow-auto p-4">
        <pre class="text-xs font-mono whitespace-pre-wrap bg-muted/30 rounded p-3">{valuesContent}</pre>
      </div>
    </div>
  </div>
{/if}

{#if historyDialogOpen}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/50" role="dialog">
    <div class="bg-background rounded-lg border shadow-lg w-full max-w-2xl max-h-[80vh] flex flex-col">
      <div class="flex items-center justify-between px-4 py-3 border-b">
        <h3 class="font-medium">History - {historyReleaseName}</h3>
        <Button variant="ghost" size="sm" onclick={() => (historyDialogOpen = false)}>Close</Button>
      </div>
      <div class="flex-1 overflow-auto p-4">
        <pre class="text-xs font-mono whitespace-pre-wrap bg-muted/30 rounded p-3">{historyContent}</pre>
      </div>
    </div>
  </div>
{/if}

{#if rollbackDialogOpen}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/50" role="dialog">
    <div class="bg-background rounded-lg border shadow-lg w-full max-w-md p-6">
      <h3 class="font-medium mb-4">Rollback - {rollbackReleaseName}</h3>
      <div class="mb-4">
        <label for="rollback-revision" class="text-xs text-muted-foreground mb-1 block">Revision Number</label>
        <input
          id="rollback-revision"
          type="text"
          bind:value={rollbackRevision}
          placeholder="e.g. 1"
          class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
        />
      </div>
      <div class="flex justify-end gap-2">
        <Button variant="outline" size="sm" onclick={() => (rollbackDialogOpen = false)}>Cancel</Button>
        <Button size="sm" onclick={handleRollback} disabled={!rollbackRevision.trim()}>
          <RotateCcw class="h-4 w-4 mr-1" />
          Rollback
        </Button>
      </div>
    </div>
  </div>
{/if}

{#if upgradeDialogOpen}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/50" role="dialog">
    <div class="bg-background rounded-lg border shadow-lg w-full max-w-lg p-6">
      <h3 class="font-medium mb-4">Upgrade - {upgradeReleaseName}</h3>
      <div class="space-y-3 mb-4">
        <div>
          <label for="upgrade-chart" class="text-xs text-muted-foreground mb-1 block">Chart</label>
          <input
            id="upgrade-chart"
            type="text"
            bind:value={upgradeChart}
            class="w-full h-9 rounded-md border border-input bg-background px-3 text-sm"
          />
        </div>
        <div>
          <label for="upgrade-values" class="text-xs text-muted-foreground mb-1 block">Values (YAML, optional)</label>
          <textarea
            id="upgrade-values"
            bind:value={upgradeValues}
            placeholder="# Override values"
            rows="5"
            class="w-full rounded-md border border-input bg-background px-3 py-2 text-sm font-mono"
          ></textarea>
        </div>
      </div>
      <div class="flex justify-end gap-2">
        <Button variant="outline" size="sm" onclick={() => (upgradeDialogOpen = false)}>Cancel</Button>
        <Button size="sm" onclick={handleUpgrade} disabled={upgrading || !upgradeChart.trim()}>
          <ArrowUpCircle class="h-4 w-4 mr-1" />
          {upgrading ? "Upgrading..." : "Upgrade"}
        </Button>
      </div>
    </div>
  </div>
{/if}
