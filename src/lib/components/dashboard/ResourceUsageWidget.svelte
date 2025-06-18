<script lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from "$lib/components/ui/card";
import { Progress } from "$lib/components/ui/progress";
import { Badge } from "$lib/components/ui/badge";
import { Activity, Cpu, MemoryStick, HardDrive } from "lucide-svelte";
import { dockerStore } from "$lib/stores/docker.svelte";
import { getSystemDf, type SystemDfResponse } from "$lib/services/tauri-commands";
import { onMount } from "svelte";

const systemInfo = $derived(dockerStore.systemInfo);

let systemDf = $state<SystemDfResponse | null>(null);

function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.floor(Math.log(Math.abs(bytes)) / Math.log(1024));
  return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
}

const memoryTotal = $derived(() => {
  if (!systemInfo) return 0;
  return systemInfo.info.mem_total;
});

const cpuCount = $derived(() => {
  if (!systemInfo) return 0;
  return systemInfo.info.ncpu;
});

const diskUsagePercent = $derived(() => {
  if (!systemDf) return 0;
  // no real disk total from docker, so just show usage vs a 100GB yardstick
  const referenceSize = 100 * 1024 * 1024 * 1024;
  return Math.min(100, Math.round((systemDf.total_size / referenceSize) * 100));
});

onMount(async () => {
  try {
    systemDf = await getSystemDf();
  } catch {
    // silently ignore
  }
});
</script>

<Card class="border-2 hover:border-muted-foreground/20 transition-colors h-full">
  <CardHeader class="flex flex-row items-center justify-between space-y-0 pb-3">
    <CardTitle class="text-sm font-medium text-muted-foreground">Resource Usage</CardTitle>
    <Activity class="h-5 w-5 text-muted-foreground" />
  </CardHeader>
  <CardContent class="space-y-5">
    <div class="space-y-2">
      <div class="flex items-center justify-between text-sm">
        <div class="flex items-center gap-2">
          <Cpu class="h-4 w-4 text-blue-600" />
          <span>CPU</span>
        </div>
        <span class="text-muted-foreground">
          {cpuCount()} cores available
        </span>
      </div>
      <div class="h-2 w-full bg-muted rounded-full overflow-hidden">
        <div class="h-full bg-blue-600 rounded-full transition-all" style="width: 0%"></div>
      </div>
    </div>

    <div class="space-y-2">
      <div class="flex items-center justify-between text-sm">
        <div class="flex items-center gap-2">
          <MemoryStick class="h-4 w-4 text-purple-600" />
          <span>Memory</span>
        </div>
        <span class="text-muted-foreground">
          {memoryTotal() > 0 ? formatBytes(memoryTotal()) : "N/A"} total
        </span>
      </div>
      <div class="h-2 w-full bg-muted rounded-full overflow-hidden">
        <div class="h-full bg-purple-600 rounded-full transition-all" style="width: 0%"></div>
      </div>
    </div>

    <div class="space-y-2">
      <div class="flex items-center justify-between text-sm">
        <div class="flex items-center gap-2">
          <HardDrive class="h-4 w-4 text-orange-600" />
          <span>Docker Disk</span>
        </div>
        <span class="text-muted-foreground">
          {systemDf ? formatBytes(systemDf.total_size) : "N/A"}
        </span>
      </div>
      <div class="h-2 w-full bg-muted rounded-full overflow-hidden">
        <div
          class="h-full rounded-full transition-all {diskUsagePercent() > 80 ? 'bg-red-600' : diskUsagePercent() > 50 ? 'bg-orange-600' : 'bg-green-600'}"
          style="width: {diskUsagePercent()}%"
        ></div>
      </div>
    </div>

    {#if systemDf}
      <div class="pt-2 border-t space-y-1 text-xs text-muted-foreground">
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
      </div>
    {/if}
  </CardContent>
</Card>
