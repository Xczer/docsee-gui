<script lang="ts">
import * as Alert from "$lib/components/ui/alert";
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import {
	Card,
	CardContent,
	CardDescription,
	CardHeader,
	CardTitle,
} from "$lib/components/ui/card";
import { Separator } from "$lib/components/ui/separator";
import * as Table from "$lib/components/ui/table";
import {
	Activity,
	AlertCircle,
	ArrowRight,
	CheckCircle,
	Container as ContainerIcon,
	Database,
	HardDrive,
	HeartPulse,
	Info,
	Layers,
	Network,
	Play,
	RefreshCw,
	Square,
	Trash2,
	Zap,
} from "lucide-svelte";
import { onDestroy, onMount } from "svelte";
import { _ } from "svelte-i18n";
import { toast } from "svelte-sonner";

import {
	type DockerEvent,
	type SystemDfResponse,
	getDockerEvents,
	getSystemDf,
	systemPrune,
} from "$lib/services/tauri-commands";
import { containersStore } from "$lib/stores/containers.svelte";
import { dockerStore } from "$lib/stores/docker.svelte";
import type { Container } from "$lib/types/container";

let isRefreshing = $state(false);
let connectionAttempts = $state(0);
const maxRetries = 3;

const connectionStatus = $derived(dockerStore.connectionStatus);
const systemStats = $derived(dockerStore.systemStats);
const systemInfo = $derived(dockerStore.systemInfo);
const dockerError = $derived(dockerStore.dockerError);
const isConnecting = $derived(dockerStore.isConnecting);

const containers = $derived(containersStore.containers);
const isLoadingContainers = $derived(containersStore.isLoadingContainers);
const containerError = $derived(containersStore.containerError);

// fall back to counting containers ourselves until systemStats lands
const dashboardStats = $derived(() => {
	if (!systemStats) {
		return {
			totalContainers: containers.length,
			runningContainers: containers.filter((c) => c.state === "running").length,
			stoppedContainers: containers.filter(
				(c) => c.state === "exited" || c.state === "created",
			).length,
			pausedContainers: containers.filter((c) => c.state === "paused").length,
			totalImages: 0,
			totalVolumes: 0,
			totalNetworks: 0,
		};
	}

	return {
		totalContainers: systemStats.containers_total,
		runningContainers: systemStats.containers_running,
		stoppedContainers: systemStats.containers_stopped,
		pausedContainers: systemStats.containers_paused,
		totalImages: systemStats.images_total,
		totalVolumes: systemStats.volumes_total,
		totalNetworks: systemStats.networks_total,
	};
});

// newest 5 for the dashboard table
const recentContainers = $derived(
	containers
		.slice()
		.sort((a, b) => b.created - a.created)
		.slice(0, 5),
);

const connectionStatusInfo = $derived(() => {
	if (isConnecting) {
		return {
			color: "text-blue-600",
			text: "Connecting...",
			variant: "default" as const,
		};
	}
	if (connectionStatus.connected) {
		return {
			color: "text-green-600",
			text: "Connected",
			variant: "default" as const,
		};
	}
	return {
		color: "text-red-600",
		text: "Disconnected",
		variant: "destructive" as const,
	};
});

function formatBytes(bytes: number): string {
	if (bytes === 0) return "0 B";
	const units = ["B", "KB", "MB", "GB", "TB"];
	const i = Math.floor(Math.log(Math.abs(bytes)) / Math.log(1024));
	return `${(bytes / 1024 ** i).toFixed(1)} ${units[i]}`;
}

const diskUsageTotal = $derived(() => {
	if (!systemDf) return "N/A";
	return formatBytes(systemDf.total_size);
});

async function loadSystemDf() {
	try {
		isLoadingDf = true;
		systemDf = await getSystemDf();
	} catch (error) {
		console.error("Failed to load system disk usage:", error);
	} finally {
		isLoadingDf = false;
	}
}

let systemDf = $state<SystemDfResponse | null>(null);
let isLoadingDf = $state(false);

let recentEvents = $state<DockerEvent[]>([]);
let isLoadingEvents = $state(false);

// container state split as percentages for the donut
const donutSegments = $derived(() => {
	const stats = dashboardStats();
	const total = stats.totalContainers;
	if (total === 0) return { running: 0, stopped: 0, paused: 0, empty: true };

	const running = (stats.runningContainers / total) * 100;
	const stopped = (stats.stoppedContainers / total) * 100;
	const paused = (stats.pausedContainers / total) * 100;
	return { running, stopped, paused, empty: false };
});

function describeArc(
	cx: number,
	cy: number,
	r: number,
	startAngle: number,
	endAngle: number,
): string {
	const start = polarToCartesian(cx, cy, r, endAngle);
	const end = polarToCartesian(cx, cy, r, startAngle);
	const largeArcFlag = endAngle - startAngle <= 180 ? "0" : "1";
	return `M ${start.x} ${start.y} A ${r} ${r} 0 ${largeArcFlag} 0 ${end.x} ${end.y}`;
}

function polarToCartesian(cx: number, cy: number, r: number, angleDeg: number) {
	const angleRad = ((angleDeg - 90) * Math.PI) / 180.0;
	return { x: cx + r * Math.cos(angleRad), y: cy + r * Math.sin(angleRad) };
}

function getActionColor(action: string) {
	if (
		action.includes("create") ||
		action.includes("start") ||
		action.includes("pull")
	) {
		return "bg-green-500/10 text-green-600 border-green-500/20";
	}
	if (
		action.includes("destroy") ||
		action.includes("remove") ||
		action.includes("delete") ||
		action.includes("kill")
	) {
		return "bg-red-500/10 text-red-600 border-red-500/20";
	}
	if (
		action.includes("stop") ||
		action.includes("pause") ||
		action.includes("die")
	) {
		return "bg-yellow-500/10 text-yellow-600 border-yellow-500/20";
	}
	if (action.includes("restart") || action.includes("update")) {
		return "bg-blue-500/10 text-blue-600 border-blue-500/20";
	}
	return "bg-muted text-muted-foreground";
}

function formatEventTimestamp(timestamp: number) {
	const date = new Date(timestamp * 1000);
	return date.toLocaleTimeString([], {
		hour: "2-digit",
		minute: "2-digit",
		second: "2-digit",
	});
}

async function loadRecentEvents() {
	try {
		isLoadingEvents = true;
		const result = await getDockerEvents(300);
		recentEvents = result.sort((a, b) => b.timestamp - a.timestamp).slice(0, 5);
	} catch (error) {
		console.error("Failed to load events:", error);
	} finally {
		isLoadingEvents = false;
	}
}

async function initializeDashboard() {
	isRefreshing = true;
	connectionAttempts++;

	try {
		await dockerStore.initializeDockerConnection();

		if (dockerStore.connectionStatus.connected) {
			await Promise.all([
				dockerStore.loadSystemInfo(),
				dockerStore.loadSystemStats(),
				containersStore.loadContainers(true),
				loadRecentEvents(),
				loadSystemDf(),
			]);

			toast.success("Dashboard refreshed successfully");
			connectionAttempts = 0;
		} else {
			throw new Error(
				dockerStore.connectionStatus.error || "Failed to connect to Docker",
			);
		}
	} catch (error) {
		console.error("Failed to initialize dashboard:", error);
		const errorMessage =
			error instanceof Error ? error.message : "Unknown error";

		if (connectionAttempts < maxRetries) {
			toast.error(
				`Connection failed. Retrying... (${connectionAttempts}/${maxRetries})`,
			);
			setTimeout(() => initializeDashboard(), 2000);
		} else {
			toast.error(`Failed to connect to Docker: ${errorMessage}`);
		}
	} finally {
		isRefreshing = false;
	}
}

async function handleRefresh() {
	if (isRefreshing) return;

	connectionAttempts = 0;
	await initializeDashboard();
}

// docker jams the health into the status string like "Up 2 hours (healthy)"
function getHealthStatus(
	container: Container,
): { status: string; color: string } | null {
	const statusStr = container.status?.toLowerCase() || "";
	if (statusStr.includes("(healthy)"))
		return { status: "healthy", color: "text-green-600" };
	if (statusStr.includes("(unhealthy)"))
		return { status: "unhealthy", color: "text-red-600" };
	if (statusStr.includes("(health: starting)"))
		return { status: "starting", color: "text-yellow-600" };
	return null;
}

async function handleContainerAction(action: string, container: any) {
	try {
		const success = await containersStore.performContainerAction(
			action as any,
			container.id,
		);

		if (success) {
			toast.success(
				`${action} action completed for ${container.names[0] || container.id}`,
			);
			if (connectionStatus.connected) {
				await dockerStore.loadSystemStats();
			}
		} else {
			throw new Error(
				containersStore.containerError || `Failed to ${action} container`,
			);
		}
	} catch (error: any) {
		console.error(`Failed to ${action} container:`, error);
		toast.error(`Failed to ${action} container: ${error.message}`);
	}
}

function getContainerDisplayName(container: any) {
	return (
		container.names[0]?.replace(/^\//, "") || container.id.substring(0, 12)
	);
}

function getContainerPorts(container: Container) {
	if (!container.ports || container.ports.length === 0) {
		return "No ports";
	}

	// set dedupes, docker often repeats the same mapping for ipv4+ipv6
	const uniquePorts = new Set<string>();

	for (const port of container.ports) {
		if (port.public_port) {
			uniquePorts.add(`${port.public_port}:${port.private_port}`);
		} else {
			uniquePorts.add(`${port.private_port}/${port.type}`);
		}
	}

	return Array.from(uniquePorts).join(", ");
}

function formatTimeSince(timestamp: number) {
	const now = Date.now() / 1000;
	const diff = now - timestamp;

	if (diff < 60) return "Just now";
	if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
	if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
	return `${Math.floor(diff / 86400)}d ago`;
}

onMount(async () => {
	await initializeDashboard();

	dockerStore.startAutoRefresh(10000);
	containersStore.startAutoRefresh(5000);
});

onDestroy(() => {
	dockerStore.stopAutoRefresh();
	containersStore.stopAutoRefresh();
});
</script>

<svelte:head>
  <title>DocSee - Docker Dashboard</title>
</svelte:head>

<div class="space-y-8">
  <div class="flex items-start justify-between">
    <div class="space-y-2">
      <h1 class="text-4xl font-bold tracking-tight">{$_('dashboard.title')}</h1>
      <p class="text-lg text-muted-foreground">
        {$_('dashboard.subtitle')}
      </p>

      <div class="flex items-center gap-3 mt-4">
        <div class="flex items-center gap-2">
          <div
            class="h-2 w-2 rounded-full {connectionStatus.connected
              ? 'bg-green-500'
              : 'bg-red-500'}"
          ></div>
          <span class="text-sm font-medium {connectionStatusInfo().color}">
            {connectionStatusInfo().text}
          </span>
        </div>

        {#if connectionStatus.version}
          <Badge variant="outline" class="text-xs">
            Docker {connectionStatus.version}
          </Badge>
        {/if}

        {#if connectionStatus.api_version}
          <Badge variant="outline" class="text-xs">
            API {connectionStatus.api_version}
          </Badge>
        {/if}
      </div>
    </div>

    <div class="flex items-center gap-3">
      <Button
        onclick={handleRefresh}
        disabled={isRefreshing}
        variant="outline"
        class="min-w-[120px]"
      >
        <RefreshCw class="mr-2 h-4 w-4 {isRefreshing ? 'animate-spin' : ''}" />
        {isRefreshing ? "Refreshing..." : "Refresh"}
      </Button>

      {#if !connectionStatus.connected}
        <Button
          onclick={() => dockerStore.connectToDocker()}
          disabled={isConnecting}
        >
          <Activity class="mr-2 h-4 w-4" />
          {isConnecting ? "Connecting..." : "Connect"}
        </Button>
      {/if}
    </div>
  </div>

  {#if dockerError || containerError}
    <Alert.Root variant="destructive">
      <AlertCircle class="h-4 w-4" />
      <Alert.Title>Error</Alert.Title>
      <Alert.Description>
        {dockerError || containerError}
      </Alert.Description>
    </Alert.Root>
  {/if}

  <!-- stat cards -->
  <div class="grid gap-6 md:grid-cols-2 lg:grid-cols-4">
    <Card class="card-lift border-2 hover:border-muted-foreground/20 stagger-1">
      <CardHeader
        class="flex flex-row items-center justify-between space-y-0 pb-3"
      >
        <CardTitle class="text-sm font-medium text-muted-foreground"
          >{$_('dashboard.total_containers')}</CardTitle
        >
        <ContainerIcon class="h-5 w-5 text-muted-foreground" />
      </CardHeader>
      <CardContent class="space-y-2">
        <div class="text-3xl font-bold">{dashboardStats().totalContainers}</div>
        {#if dashboardStats().runningContainers > 0}
          <Badge variant="default" class="bg-green-600 hover:bg-green-600/80">
            {dashboardStats().runningContainers} running
          </Badge>
        {:else}
          <Badge variant="secondary">No containers running</Badge>
        {/if}
      </CardContent>
    </Card>

    <Card class="card-lift border-2 hover:border-muted-foreground/20 stagger-2">
      <CardHeader
        class="flex flex-row items-center justify-between space-y-0 pb-3"
      >
        <CardTitle class="text-sm font-medium text-muted-foreground"
          >{$_('dashboard.running')}</CardTitle
        >
        <CheckCircle class="h-5 w-5 text-green-600" />
      </CardHeader>
      <CardContent class="space-y-2">
        <div class="text-3xl font-bold text-green-600">
          {dashboardStats().runningContainers}
        </div>
        <div class="flex gap-2">
          {#if dashboardStats().stoppedContainers > 0}
            <Badge variant="outline" class="text-xs">
              {dashboardStats().stoppedContainers} stopped
            </Badge>
          {/if}
          {#if dashboardStats().pausedContainers > 0}
            <Badge variant="outline" class="text-xs">
              {dashboardStats().pausedContainers} paused
            </Badge>
          {/if}
        </div>
      </CardContent>
    </Card>

    <Card class="card-lift border-2 hover:border-muted-foreground/20 stagger-3">
      <CardHeader
        class="flex flex-row items-center justify-between space-y-0 pb-3"
      >
        <CardTitle class="text-sm font-medium text-muted-foreground"
          >{$_('dashboard.images')}</CardTitle
        >
        <HardDrive class="h-5 w-5 text-muted-foreground" />
      </CardHeader>
      <CardContent class="space-y-2">
        <div class="text-3xl font-bold">{dashboardStats().totalImages}</div>
        <div class="flex gap-2">
          <Badge variant="outline" class="text-xs">
            <Database class="w-3 h-3 mr-1" />
            {dashboardStats().totalVolumes} volumes
          </Badge>
          <Badge variant="outline" class="text-xs">
            <Network class="w-3 h-3 mr-1" />
            {dashboardStats().totalNetworks} networks
          </Badge>
        </div>
      </CardContent>
    </Card>

    <Card class="card-lift border-2 hover:border-muted-foreground/20 stagger-4">
      <CardHeader
        class="flex flex-row items-center justify-between space-y-0 pb-3"
      >
        <CardTitle class="text-sm font-medium text-muted-foreground"
          >{$_('dashboard.disk_usage')}</CardTitle
        >
        <HardDrive class="h-5 w-5 text-muted-foreground" />
      </CardHeader>
      <CardContent class="space-y-3">
        <div class="text-3xl font-bold">
          {diskUsageTotal()}
        </div>
        {#if systemDf}
          <div class="space-y-1 text-xs text-muted-foreground">
            <div class="flex justify-between">
              <span>Images ({systemDf.images_count})</span>
              <span class="font-mono">{formatBytes(systemDf.images_size)}</span>
            </div>
            <div class="flex justify-between">
              <span>Containers ({systemDf.containers_count})</span>
              <span class="font-mono">{formatBytes(systemDf.containers_size)}</span>
            </div>
            <div class="flex justify-between">
              <span>Volumes ({systemDf.volumes_count})</span>
              <span class="font-mono">{formatBytes(systemDf.volumes_size)}</span>
            </div>
            {#if systemDf.build_cache_size > 0}
              <div class="flex justify-between">
                <span>Build Cache ({systemDf.build_cache_count})</span>
                <span class="font-mono">{formatBytes(systemDf.build_cache_size)}</span>
              </div>
            {/if}
          </div>
        {:else}
          <Badge variant="outline" class="text-xs">Loading...</Badge>
        {/if}
      </CardContent>
    </Card>
  </div>

  <div class="grid gap-6 lg:grid-cols-3">
    <Card class="border-2 hover:border-muted-foreground/20 transition-colors lg:col-span-1">
      <CardHeader class="pb-2">
        <CardTitle class="text-sm font-medium flex items-center gap-2">
          <Layers class="h-4 w-4 text-muted-foreground" />
          {$_('dashboard.container_status')}
        </CardTitle>
      </CardHeader>
      <CardContent>
        <div class="flex flex-col items-center gap-4">
          <div class="relative">
            <svg width="140" height="140" viewBox="0 0 140 140">
              {#if donutSegments().empty}
                <circle
                  cx="70" cy="70" r="52"
                  fill="none"
                  stroke="hsl(var(--muted))"
                  stroke-width="16"
                  opacity="0.4"
                />
              {:else}
                {#if donutSegments().running > 0}
                  <!-- full circle wont draw as an arc, so special-case 100% -->
                  <path
                    d={donutSegments().running >= 100
                      ? ""
                      : describeArc(70, 70, 52, 0, donutSegments().running * 3.6)}
                    fill="none"
                    stroke="var(--success)"
                    stroke-width="16"
                    stroke-linecap="round"
                  />
                  {#if donutSegments().running >= 100}
                    <circle cx="70" cy="70" r="52" fill="none" stroke="var(--success)" stroke-width="16" />
                  {/if}
                {/if}
                {#if donutSegments().stopped > 0}
                  <path
                    d={describeArc(70, 70, 52, donutSegments().running * 3.6, (donutSegments().running + donutSegments().stopped) * 3.6)}
                    fill="none"
                    stroke="var(--muted-foreground)"
                    stroke-width="16"
                    stroke-linecap="round"
                  />
                {/if}
                {#if donutSegments().paused > 0}
                  <path
                    d={describeArc(70, 70, 52, (donutSegments().running + donutSegments().stopped) * 3.6, (donutSegments().running + donutSegments().stopped + donutSegments().paused) * 3.6)}
                    fill="none"
                    stroke="var(--warning)"
                    stroke-width="16"
                    stroke-linecap="round"
                  />
                {/if}
              {/if}
            </svg>
            <div class="absolute inset-0 flex flex-col items-center justify-center">
              <span class="text-2xl font-bold">{dashboardStats().totalContainers}</span>
              <span class="text-xs text-muted-foreground">total</span>
            </div>
          </div>
          <div class="flex flex-wrap justify-center gap-4 text-sm">
            <div class="flex items-center gap-1.5">
              <div class="h-3 w-3 rounded-full bg-green-600"></div>
              <span>Running ({dashboardStats().runningContainers})</span>
            </div>
            <div class="flex items-center gap-1.5">
              <div class="h-3 w-3 rounded-full bg-zinc-500"></div>
              <span>Stopped ({dashboardStats().stoppedContainers})</span>
            </div>
            <div class="flex items-center gap-1.5">
              <div class="h-3 w-3 rounded-full bg-yellow-600"></div>
              <span>Paused ({dashboardStats().pausedContainers})</span>
            </div>
          </div>
        </div>
      </CardContent>
    </Card>

    <div class="lg:col-span-2 space-y-6">
      <div>
        <h3 class="text-sm font-medium text-muted-foreground mb-3 flex items-center gap-2">
          <Zap class="h-4 w-4" />
          {$_('dashboard.quick_actions')}
        </h3>
        <div class="grid gap-4 sm:grid-cols-3">
          <a href="/containers" class="group">
            <Card class="card-lift border-2 hover:border-green-500/40 transition-all cursor-pointer group-hover:shadow-md">
              <CardContent class="flex items-center gap-3 py-4">
                <div class="rounded-lg bg-green-500/10 p-2.5">
                  <ContainerIcon class="h-5 w-5 text-green-600" />
                </div>
                <div class="flex-1 min-w-0">
                  <p class="font-medium text-sm">Create Container</p>
                  <p class="text-xs text-muted-foreground">Launch a new container</p>
                </div>
                <ArrowRight class="h-4 w-4 text-muted-foreground opacity-0 group-hover:opacity-100 transition-opacity" />
              </CardContent>
            </Card>
          </a>
          <a href="/images" class="group">
            <Card class="card-lift border-2 hover:border-blue-500/40 transition-all cursor-pointer group-hover:shadow-md">
              <CardContent class="flex items-center gap-3 py-4">
                <div class="rounded-lg bg-blue-500/10 p-2.5">
                  <HardDrive class="h-5 w-5 text-blue-600" />
                </div>
                <div class="flex-1 min-w-0">
                  <p class="font-medium text-sm">Pull Image</p>
                  <p class="text-xs text-muted-foreground">Download from registry</p>
                </div>
                <ArrowRight class="h-4 w-4 text-muted-foreground opacity-0 group-hover:opacity-100 transition-opacity" />
              </CardContent>
            </Card>
          </a>
          <a href="/events" class="group">
            <Card class="card-lift border-2 hover:border-purple-500/40 transition-all cursor-pointer group-hover:shadow-md">
              <CardContent class="flex items-center gap-3 py-4">
                <div class="rounded-lg bg-purple-500/10 p-2.5">
                  <Activity class="h-5 w-5 text-purple-600" />
                </div>
                <div class="flex-1 min-w-0">
                  <p class="font-medium text-sm">View Events</p>
                  <p class="text-xs text-muted-foreground">Monitor activity stream</p>
                </div>
                <ArrowRight class="h-4 w-4 text-muted-foreground opacity-0 group-hover:opacity-100 transition-opacity" />
              </CardContent>
            </Card>
          </a>
        </div>
      </div>

      <Card class="border-2 hover:border-muted-foreground/20 transition-colors">
        <CardHeader class="pb-3">
          <div class="flex items-center justify-between">
            <CardTitle class="text-sm font-medium flex items-center gap-2">
              <Zap class="h-4 w-4 text-muted-foreground" />
              {$_('dashboard.recent_activity')}
            </CardTitle>
            <Button href="/events" variant="ghost" size="sm" class="text-xs">
              View all
              <ArrowRight class="ml-1 h-3 w-3" />
            </Button>
          </div>
        </CardHeader>
        <CardContent>
          {#if isLoadingEvents}
            <div class="space-y-2 py-2">
              <div class="h-10 rounded-lg shimmer"></div>
              <div class="h-10 rounded-lg shimmer stagger-1"></div>
              <div class="h-10 rounded-lg shimmer stagger-2"></div>
            </div>
          {:else if recentEvents.length === 0}
            <div class="text-center py-6 text-muted-foreground">
              <Activity class="h-8 w-8 mx-auto mb-2 opacity-50" />
              <p class="text-sm">No recent events</p>
            </div>
          {:else}
            <div class="space-y-2">
              {#each recentEvents as event (event.timestamp + event.actor_id + event.action)}
                <div class="flex items-center gap-3 rounded-lg border p-2.5 text-sm">
                  <Badge variant="outline" class="shrink-0 text-xs {getActionColor(event.action)}">
                    {event.action}
                  </Badge>
                  <span class="text-xs text-muted-foreground shrink-0">{event.event_type}</span>
                  <span class="truncate font-mono text-xs flex-1">
                    {event.actor_name || event.actor_id.substring(0, 12)}
                  </span>
                  <span class="text-xs text-muted-foreground shrink-0">
                    {formatEventTimestamp(event.timestamp)}
                  </span>
                </div>
              {/each}
            </div>
          {/if}
        </CardContent>
      </Card>
    </div>
  </div>

  {#if systemInfo}
    <Alert.Root>
      <Info class="h-4 w-4" />
      <Alert.Title>{$_('dashboard.system_info')}</Alert.Title>
      <Alert.Description class="mt-2">
        <div class="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
          <div>
            <span class="font-medium">OS:</span>
            {systemInfo.info.operating_system}
          </div>
          <div>
            <span class="font-medium">Architecture:</span>
            {systemInfo.info.architecture}
          </div>
          <div>
            <span class="font-medium">CPUs:</span>
            {systemInfo.info.ncpu}
          </div>
          <div>
            <span class="font-medium">Memory:</span>
            {Math.round(systemInfo.info.mem_total / (1024 * 1024 * 1024))}GB
          </div>
        </div>
      </Alert.Description>
    </Alert.Root>
  {/if}

  <Separator />

  <Card>
    <CardHeader>
      <div class="flex items-center justify-between">
        <div>
          <CardTitle>{$_('dashboard.recent_containers')}</CardTitle>
          <CardDescription class="mt-2">
            {#if isLoadingContainers}
              Loading container information...
            {:else}
              {recentContainers.length > 0
                ? `Showing ${recentContainers.length} of ${containers.length} containers`
                : $_('dashboard.no_containers')}
            {/if}
          </CardDescription>
        </div>

        {#if containers.length > 5}
          <Button href="/containers" variant="outline" size="sm">
            View All ({containers.length})
          </Button>
        {/if}
      </div>
    </CardHeader>

    <CardContent>
      {#if isLoadingContainers}
        <div class="space-y-3 py-4">
          <div class="h-12 rounded-lg shimmer"></div>
          <div class="h-12 rounded-lg shimmer stagger-1"></div>
          <div class="h-12 rounded-lg shimmer stagger-2"></div>
          <div class="h-12 rounded-lg shimmer stagger-3"></div>
        </div>
      {:else if recentContainers.length === 0}
        <div class="text-center py-8 text-muted-foreground">
          <ContainerIcon class="h-12 w-12 mx-auto mb-4 opacity-50" />
          <p>{$_('dashboard.no_containers')}</p>
          <p class="text-sm">
            {connectionStatus.connected
              ? "Create your first container to get started"
              : "Connect to Docker to see containers"}
          </p>
        </div>
      {:else}
        <!-- recent containers -->
        <Table.Root>
          <Table.Header>
            <Table.Row>
              <Table.Head>Container</Table.Head>
              <Table.Head>Status</Table.Head>
              <Table.Head>Image</Table.Head>
              <Table.Head>Ports</Table.Head>
              <Table.Head>Created</Table.Head>
              <Table.Head class="text-right">Actions</Table.Head>
            </Table.Row>
          </Table.Header>
          <Table.Body>
            {#each recentContainers as container (container.id)}
              <Table.Row class="hover:bg-muted/50">
                <Table.Cell>
                  <div class="font-medium">
                    {getContainerDisplayName(container)}
                  </div>
                  <div class="text-xs text-muted-foreground font-mono">
                    {container.id.substring(0, 12)}
                  </div>
                </Table.Cell>

                <Table.Cell>
                  <Badge
                    variant={container.state === "running"
                      ? "default"
                      : "secondary"}
                    class={container.state === "running"
                      ? "bg-green-600 hover:bg-green-600/80"
                      : ""}
                  >
                    {container.state}
                  </Badge>
                  {@const health = getHealthStatus(container)}
                  {#if health}
                    <Badge variant="outline" class="gap-1 text-xs {health.color} ml-1">
                      <HeartPulse class="h-3 w-3" />
                      {health.status}
                    </Badge>
                  {/if}
                </Table.Cell>

                <Table.Cell>
                  <div class="font-mono text-sm">{container.image}</div>
                  {#if container.image_id}
                    <div class="text-xs text-muted-foreground">
                      {container.image_id.substring(7, 19)}
                    </div>
                  {/if}
                </Table.Cell>

                <Table.Cell>
                  <span class="font-mono text-sm"
                    >{getContainerPorts(container)}</span
                  >
                </Table.Cell>

                <Table.Cell>
                  <span class="text-sm"
                    >{formatTimeSince(container.created)}</span
                  >
                </Table.Cell>

                <Table.Cell class="text-right">
                  <div class="flex justify-end gap-2">
                    {#if container.state === "running"}
                      <Button
                        size="sm"
                        variant="outline"
                        onclick={() => handleContainerAction("stop", container)}
                        disabled={containersStore.containerOperationInProgress ===
                          `stop-${container.id}`}
                      >
                        <Square class="h-3 w-3" />
                        <span class="sr-only">Stop container</span>
                      </Button>
                    {:else if container.state === "exited" || container.state === "created"}
                      <Button
                        size="sm"
                        variant="outline"
                        onclick={() =>
                          handleContainerAction("start", container)}
                        disabled={containersStore.containerOperationInProgress ===
                          `start-${container.id}`}
                      >
                        <Play class="h-3 w-3" />
                        <span class="sr-only">Start container</span>
                      </Button>
                    {/if}

                    <Button
                      size="sm"
                      variant="destructive"
                      onclick={() => handleContainerAction("remove", container)}
                      disabled={containersStore.containerOperationInProgress ===
                        `remove-${container.id}`}
                    >
                      <Trash2 class="h-3 w-3" />
                      <span class="sr-only">Remove container</span>
                    </Button>
                  </div>
                </Table.Cell>
              </Table.Row>
            {/each}
          </Table.Body>
        </Table.Root>
      {/if}
    </CardContent>
  </Card>
</div>
