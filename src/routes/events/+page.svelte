<script lang="ts">
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import * as Card from "$lib/components/ui/card";
import { Input } from "$lib/components/ui/input";
import * as Select from "$lib/components/ui/select";
import { Separator } from "$lib/components/ui/separator";
import {
	type DockerEvent,
	getDockerEvents,
} from "$lib/services/tauri-commands";
import {
	Activity,
	AlertCircle,
	Box,
	Clock,
	Container,
	Database,
	Filter,
	HardDrive,
	Network,
	Pause,
	Play,
	RefreshCw,
	Search,
	Trash2,
	Zap,
} from "lucide-svelte";
import { onDestroy, onMount } from "svelte";
import { toast } from "svelte-sonner";

let events = $state<DockerEvent[]>([]);
let isLoading = $state(false);
let searchTerm = $state("");
let typeFilter = $state("all");
let timeRange = $state("300");
let autoRefresh = $state(true);
let refreshInterval: ReturnType<typeof setInterval> | null = null;

const filteredEvents = $derived(() => {
	let filtered = events;

	if (typeFilter !== "all") {
		filtered = filtered.filter((e) => e.event_type === typeFilter);
	}

	if (searchTerm.trim()) {
		const term = searchTerm.toLowerCase();
		filtered = filtered.filter(
			(e) =>
				e.action.toLowerCase().includes(term) ||
				e.actor_name.toLowerCase().includes(term) ||
				e.actor_id.toLowerCase().includes(term) ||
				e.event_type.toLowerCase().includes(term),
		);
	}

	return filtered.sort((a, b) => b.timestamp - a.timestamp);
});

const eventStats = $derived(() => {
	return {
		total: events.length,
		container: events.filter((e) => e.event_type === "container").length,
		image: events.filter((e) => e.event_type === "image").length,
		network: events.filter((e) => e.event_type === "network").length,
		volume: events.filter((e) => e.event_type === "volume").length,
	};
});

async function loadEvents() {
	try {
		isLoading = true;
		const result = await getDockerEvents(Number.parseInt(timeRange));
		events = result;
	} catch (error: any) {
		console.error("Failed to load events:", error);
		toast.error("Failed to load Docker events");
	} finally {
		isLoading = false;
	}
}

function getEventIcon(type: string) {
	switch (type) {
		case "container":
			return Container;
		case "image":
			return HardDrive;
		case "network":
			return Network;
		case "volume":
			return Database;
		default:
			return Activity;
	}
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

function formatTimestamp(timestamp: number) {
	const date = new Date(timestamp * 1000);
	return date.toLocaleTimeString([], {
		hour: "2-digit",
		minute: "2-digit",
		second: "2-digit",
	});
}

function formatTimestampFull(timestamp: number) {
	const date = new Date(timestamp * 1000);
	return date.toLocaleString();
}

function startAutoRefresh() {
	if (refreshInterval) clearInterval(refreshInterval);
	refreshInterval = setInterval(loadEvents, 5000);
}

function stopAutoRefresh() {
	if (refreshInterval) {
		clearInterval(refreshInterval);
		refreshInterval = null;
	}
}

$effect(() => {
	if (autoRefresh) {
		startAutoRefresh();
	} else {
		stopAutoRefresh();
	}
});

onMount(async () => {
	await loadEvents();
});

onDestroy(() => {
	stopAutoRefresh();
});
</script>

<svelte:head>
  <title>Events - DocSee</title>
</svelte:head>

<div class="space-y-6">
  <!-- Header -->
  <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
    <div class="space-y-1">
      <h1 class="text-3xl font-bold tracking-tight">Event Stream</h1>
      <p class="text-muted-foreground">
        Real-time Docker events and activity monitoring
      </p>
    </div>
    <div class="flex items-center gap-3">
      <Button
        variant={autoRefresh ? "default" : "outline"}
        size="sm"
        onclick={() => (autoRefresh = !autoRefresh)}
      >
        {#if autoRefresh}
          <Pause class="mr-2 h-4 w-4" />
          Pause
        {:else}
          <Play class="mr-2 h-4 w-4" />
          Resume
        {/if}
      </Button>
      <Button variant="outline" size="sm" onclick={loadEvents} disabled={isLoading}>
        <RefreshCw class="mr-2 h-4 w-4 {isLoading ? 'animate-spin' : ''}" />
        Refresh
      </Button>
    </div>
  </div>

  <!-- Stats Cards -->
  <div class="grid gap-4 md:grid-cols-5">
    <Card.Root class="border-2 hover:border-muted-foreground/20 transition-colors">
      <Card.Content class="p-4 flex items-center gap-3">
        <Zap class="h-5 w-5 text-muted-foreground" />
        <div>
          <div class="text-2xl font-bold">{eventStats().total}</div>
          <div class="text-xs text-muted-foreground">Total Events</div>
        </div>
      </Card.Content>
    </Card.Root>
    <Card.Root class="border-2 hover:border-blue-500/20 transition-colors">
      <Card.Content class="p-4 flex items-center gap-3">
        <Container class="h-5 w-5 text-blue-500" />
        <div>
          <div class="text-2xl font-bold">{eventStats().container}</div>
          <div class="text-xs text-muted-foreground">Container</div>
        </div>
      </Card.Content>
    </Card.Root>
    <Card.Root class="border-2 hover:border-purple-500/20 transition-colors">
      <Card.Content class="p-4 flex items-center gap-3">
        <HardDrive class="h-5 w-5 text-purple-500" />
        <div>
          <div class="text-2xl font-bold">{eventStats().image}</div>
          <div class="text-xs text-muted-foreground">Image</div>
        </div>
      </Card.Content>
    </Card.Root>
    <Card.Root class="border-2 hover:border-green-500/20 transition-colors">
      <Card.Content class="p-4 flex items-center gap-3">
        <Network class="h-5 w-5 text-green-500" />
        <div>
          <div class="text-2xl font-bold">{eventStats().network}</div>
          <div class="text-xs text-muted-foreground">Network</div>
        </div>
      </Card.Content>
    </Card.Root>
    <Card.Root class="border-2 hover:border-orange-500/20 transition-colors">
      <Card.Content class="p-4 flex items-center gap-3">
        <Database class="h-5 w-5 text-orange-500" />
        <div>
          <div class="text-2xl font-bold">{eventStats().volume}</div>
          <div class="text-xs text-muted-foreground">Volume</div>
        </div>
      </Card.Content>
    </Card.Root>
  </div>

  <!-- Filters -->
  <Card.Root>
    <Card.Content class="p-4">
      <div class="flex flex-col gap-4 sm:flex-row sm:items-center">
        <div class="relative flex-1">
          <Search class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            placeholder="Search events by action, name, or ID..."
            bind:value={searchTerm}
            class="pl-10"
          />
        </div>
        <Select.Root type="single" bind:value={typeFilter}>
          <Select.Trigger class="w-full sm:w-[160px]">
            <Filter class="mr-2 h-4 w-4" />
            <span class="truncate">
              {typeFilter === "all" ? "All Types" : typeFilter.charAt(0).toUpperCase() + typeFilter.slice(1)}
            </span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="all">All Types</Select.Item>
            <Select.Item value="container">Container</Select.Item>
            <Select.Item value="image">Image</Select.Item>
            <Select.Item value="network">Network</Select.Item>
            <Select.Item value="volume">Volume</Select.Item>
          </Select.Content>
        </Select.Root>
        <Select.Root type="single" bind:value={timeRange}>
          <Select.Trigger class="w-full sm:w-[160px]">
            <Clock class="mr-2 h-4 w-4" />
            <span class="truncate">
              {timeRange === "60" ? "Last 1 min" : timeRange === "300" ? "Last 5 min" : timeRange === "900" ? "Last 15 min" : timeRange === "3600" ? "Last 1 hour" : "Last 24 hours"}
            </span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="60">Last 1 minute</Select.Item>
            <Select.Item value="300">Last 5 minutes</Select.Item>
            <Select.Item value="900">Last 15 minutes</Select.Item>
            <Select.Item value="3600">Last 1 hour</Select.Item>
            <Select.Item value="86400">Last 24 hours</Select.Item>
          </Select.Content>
        </Select.Root>
      </div>
    </Card.Content>
  </Card.Root>

  <!-- Event Feed -->
  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-2">
        <Activity class="h-5 w-5" />
        Live Event Feed
        {#if autoRefresh}
          <span class="relative flex h-2 w-2">
            <span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-green-400 opacity-75"></span>
            <span class="relative inline-flex rounded-full h-2 w-2 bg-green-500"></span>
          </span>
        {/if}
      </Card.Title>
      <Card.Description>
        {filteredEvents().length} events
        {#if typeFilter !== "all"}
          &bull; Filtered by {typeFilter}
        {/if}
      </Card.Description>
    </Card.Header>
    <Card.Content>
      {#if isLoading && events.length === 0}
        <div class="flex items-center justify-center py-12">
          <RefreshCw class="h-6 w-6 animate-spin mr-2" />
          <span>Loading events...</span>
        </div>
      {:else if filteredEvents().length === 0}
        <div class="flex flex-col items-center justify-center py-12 text-center">
          <Zap class="mb-4 h-12 w-12 text-muted-foreground/50" />
          <h3 class="mb-2 text-lg font-semibold">No events found</h3>
          <p class="text-sm text-muted-foreground max-w-md">
            {searchTerm || typeFilter !== "all"
              ? "No events match your current filters."
              : "No Docker events in the selected time range. Try increasing the time range or perform some Docker operations."}
          </p>
        </div>
      {:else}
        <div class="space-y-1">
          {#each filteredEvents() as event, i (event.timestamp + '-' + event.actor_id + '-' + event.action + '-' + i)}
            {@const EventIcon = getEventIcon(event.event_type)}
            <div class="flex items-start gap-3 p-3 rounded-lg hover:bg-muted/50 transition-colors group">
              <div class="mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-muted group-hover:bg-background transition-colors">
                <EventIcon class="h-4 w-4" />
              </div>
              <div class="flex-1 min-w-0">
                <div class="flex items-center gap-2 flex-wrap">
                  <Badge variant="outline" class="{getActionColor(event.action)} text-xs font-medium">
                    {event.action}
                  </Badge>
                  <Badge variant="outline" class="text-xs">
                    {event.event_type}
                  </Badge>
                  {#if event.actor_name}
                    <span class="text-sm font-medium truncate">{event.actor_name}</span>
                  {/if}
                </div>
                <div class="text-xs text-muted-foreground mt-1 font-mono truncate">
                  {event.actor_id ? event.actor_id.substring(0, 16) : 'N/A'}
                </div>
              </div>
              <div class="text-xs text-muted-foreground shrink-0" title={formatTimestampFull(event.timestamp)}>
                {formatTimestamp(event.timestamp)}
              </div>
            </div>
            {#if i < filteredEvents().length - 1}
              <Separator class="ml-11" />
            {/if}
          {/each}
        </div>
      {/if}
    </Card.Content>
  </Card.Root>
</div>
