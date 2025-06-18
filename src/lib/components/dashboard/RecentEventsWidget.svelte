<script lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from "$lib/components/ui/card";
import { Badge } from "$lib/components/ui/badge";
import { Button } from "$lib/components/ui/button";
import { Activity, ArrowRight, RefreshCw } from "lucide-svelte";
import { getDockerEvents, type DockerEvent } from "$lib/services/tauri-commands";
import { onMount } from "svelte";

let recentEvents = $state<DockerEvent[]>([]);
let isLoading = $state(false);

function getActionColor(action: string) {
  if (action.includes("create") || action.includes("start") || action.includes("pull")) {
    return "bg-green-500/10 text-green-600 border-green-500/20";
  }
  if (action.includes("destroy") || action.includes("remove") || action.includes("delete") || action.includes("kill")) {
    return "bg-red-500/10 text-red-600 border-red-500/20";
  }
  if (action.includes("stop") || action.includes("pause") || action.includes("die")) {
    return "bg-yellow-500/10 text-yellow-600 border-yellow-500/20";
  }
  if (action.includes("restart") || action.includes("update")) {
    return "bg-blue-500/10 text-blue-600 border-blue-500/20";
  }
  return "bg-muted text-muted-foreground";
}

function formatTimestamp(timestamp: number) {
  const date = new Date(timestamp * 1000);
  return date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" });
}

async function loadEvents() {
  isLoading = true;
  try {
    const result = await getDockerEvents(300);
    recentEvents = result.sort((a, b) => b.timestamp - a.timestamp).slice(0, 5);
  } catch {
    // silently ignore
  } finally {
    isLoading = false;
  }
}

onMount(() => {
  loadEvents();
});
</script>

<Card class="border-2 hover:border-muted-foreground/20 transition-colors h-full">
  <CardHeader class="pb-3">
    <div class="flex items-center justify-between">
      <CardTitle class="text-sm font-medium flex items-center gap-2">
        <Activity class="h-4 w-4 text-muted-foreground" />
        Recent Events
      </CardTitle>
      <div class="flex items-center gap-1">
        <Button variant="ghost" size="sm" onclick={loadEvents} disabled={isLoading} class="h-7 w-7 p-0">
          <RefreshCw class="h-3 w-3 {isLoading ? 'animate-spin' : ''}" />
        </Button>
        <Button href="/events" variant="ghost" size="sm" class="text-xs h-7">
          View all
          <ArrowRight class="ml-1 h-3 w-3" />
        </Button>
      </div>
    </div>
  </CardHeader>
  <CardContent>
    {#if isLoading}
      <div class="flex items-center justify-center py-6">
        <RefreshCw class="h-4 w-4 animate-spin mr-2" />
        <span class="text-sm text-muted-foreground">Loading events...</span>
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
              {formatTimestamp(event.timestamp)}
            </span>
          </div>
        {/each}
      </div>
    {/if}
  </CardContent>
</Card>
