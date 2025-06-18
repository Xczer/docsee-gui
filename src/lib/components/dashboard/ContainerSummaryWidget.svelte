<script lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from "$lib/components/ui/card";
import { Badge } from "$lib/components/ui/badge";
import {
  Container as ContainerIcon,
  CheckCircle,
  Square,
  Pause,
} from "lucide-svelte";
import { containersStore } from "$lib/stores/containers.svelte";
import { dockerStore } from "$lib/stores/docker.svelte";

const systemStats = $derived(dockerStore.systemStats);
const containers = $derived(containersStore.containers);

const stats = $derived(() => {
  if (systemStats) {
    return {
      total: systemStats.containers_total,
      running: systemStats.containers_running,
      stopped: systemStats.containers_stopped,
      paused: systemStats.containers_paused,
    };
  }
  return {
    total: containers.length,
    running: containers.filter((c) => c.state === "running").length,
    stopped: containers.filter((c) => c.state === "exited" || c.state === "created").length,
    paused: containers.filter((c) => c.state === "paused").length,
  };
});
</script>

<Card class="border-2 hover:border-muted-foreground/20 transition-colors h-full">
  <CardHeader class="flex flex-row items-center justify-between space-y-0 pb-3">
    <CardTitle class="text-sm font-medium text-muted-foreground">Container Summary</CardTitle>
    <ContainerIcon class="h-5 w-5 text-muted-foreground" />
  </CardHeader>
  <CardContent>
    <div class="text-3xl font-bold mb-3">{stats().total}</div>
    <div class="space-y-2">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2 text-sm">
          <CheckCircle class="h-4 w-4 text-green-600" />
          <span>Running</span>
        </div>
        <Badge variant="default" class="bg-green-600 hover:bg-green-600/80">{stats().running}</Badge>
      </div>
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2 text-sm">
          <Square class="h-4 w-4 text-zinc-500" />
          <span>Stopped</span>
        </div>
        <Badge variant="secondary">{stats().stopped}</Badge>
      </div>
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2 text-sm">
          <Pause class="h-4 w-4 text-yellow-600" />
          <span>Paused</span>
        </div>
        <Badge variant="outline">{stats().paused}</Badge>
      </div>
    </div>

    <!-- Mini donut -->
    <div class="flex justify-center mt-4">
      <div class="relative">
        <svg width="80" height="80" viewBox="0 0 80 80">
          {#if stats().total === 0}
            <circle cx="40" cy="40" r="30" fill="none" stroke="hsl(var(--muted))" stroke-width="10" opacity="0.4" />
          {:else}
            {#if stats().running > 0}
              <circle
                cx="40" cy="40" r="30"
                fill="none"
                stroke="#16a34a"
                stroke-width="10"
                stroke-dasharray="{(stats().running / stats().total) * 188.5} 188.5"
                stroke-dashoffset="0"
                transform="rotate(-90 40 40)"
              />
            {/if}
            {#if stats().stopped > 0}
              <circle
                cx="40" cy="40" r="30"
                fill="none"
                stroke="#71717a"
                stroke-width="10"
                stroke-dasharray="{(stats().stopped / stats().total) * 188.5} 188.5"
                stroke-dashoffset="{-(stats().running / stats().total) * 188.5}"
                transform="rotate(-90 40 40)"
              />
            {/if}
            {#if stats().paused > 0}
              <circle
                cx="40" cy="40" r="30"
                fill="none"
                stroke="#ca8a04"
                stroke-width="10"
                stroke-dasharray="{(stats().paused / stats().total) * 188.5} 188.5"
                stroke-dashoffset="{-((stats().running + stats().stopped) / stats().total) * 188.5}"
                transform="rotate(-90 40 40)"
              />
            {/if}
          {/if}
        </svg>
        <div class="absolute inset-0 flex items-center justify-center">
          <span class="text-sm font-bold">{stats().total}</span>
        </div>
      </div>
    </div>
  </CardContent>
</Card>
