<script lang="ts">
  import {
    RefreshCw,
    AlertCircle,
    LayoutDashboard,
    Zap,
    HardDrive,
    Heart,
    List,
    Hash,
    FileText,
    BarChart3,
  } from "lucide-svelte";

  import * as Card from "$lib/components/ui/card";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Separator } from "$lib/components/ui/separator";
  import { ScrollArea } from "$lib/components/ui/scroll-area";

  import type { Plugin } from "$lib/stores/plugins.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { onMount, onDestroy } from "svelte";

  interface Props {
    plugin: Plugin;
  }

  let { plugin }: Props = $props();

  let data = $state<string | null>(null);
  let parsedLines = $state<string[]>([]);
  let numericValue = $state<number | null>(null);
  let isLoading = $state(false);
  let error = $state<string | null>(null);
  let lastRefreshed = $state<Date | null>(null);
  let refreshTimer: ReturnType<typeof setInterval> | null = null;

  const widgetConfig = $derived(plugin.widgetConfig);
  const sizeClasses = $derived.by(() => {
    switch (widgetConfig?.size) {
      case "small":
        return "col-span-1";
      case "large":
        return "col-span-3";
      case "medium":
      default:
        return "col-span-2";
    }
  });

  const displayIcon = $derived.by(() => {
    if (!widgetConfig) return LayoutDashboard;
    // guess icon from name first, else fall back to display type
    if (plugin.name.toLowerCase().includes("disk")) return HardDrive;
    if (plugin.name.toLowerCase().includes("health")) return Heart;
    switch (widgetConfig.displayType) {
      case "list":
        return List;
      case "number":
        return Hash;
      case "chart":
        return BarChart3;
      case "text":
      default:
        return FileText;
    }
  });

  async function fetchData() {
    if (!widgetConfig) return;

    isLoading = true;
    error = null;

    try {
      let rawData: string;

      if (widgetConfig.dataSource.type === "command") {
        // try the real backend runner, if that command isnt wired up yet
        // we fake it with simulateCommand below for the known docker ones
        try {
          const result = await invoke<string>("run_plugin_command", {
            command: widgetConfig.dataSource.command,
          });
          rawData = result;
        } catch {
          rawData = await simulateCommand(widgetConfig.dataSource.command);
        }
      } else {
        const response = await fetch(widgetConfig.dataSource.url);
        if (!response.ok) {
          throw new Error(`HTTP ${response.status}: ${response.statusText}`);
        }
        rawData = await response.text();
      }

      data = rawData;
      lastRefreshed = new Date();

      switch (widgetConfig.displayType) {
        case "list":
          parsedLines = rawData
            .split("\n")
            .map((l) => l.trim())
            .filter((l) => l.length > 0);
          break;
        case "number": {
          const nums = rawData.match(/[\d.]+/);
          numericValue = nums ? parseFloat(nums[0]) : null;
          break;
        }
        case "chart":
          parsedLines = rawData
            .split("\n")
            .map((l) => l.trim())
            .filter((l) => l.length > 0);
          break;
        case "text":
        default:
          break;
      }
    } catch (err: any) {
      console.error(`Plugin "${plugin.name}" data fetch error:`, err);
      error = typeof err === "string" ? err : err?.message || "Failed to fetch data";
    } finally {
      isLoading = false;
    }
  }

  // stand-in for a few docker cmds till a real shell exec exists on the backend
  async function simulateCommand(command: string): Promise<string> {
    if (command.includes("docker system df")) {
      try {
        const result = await invoke<any>("get_system_df_cmd");
        const lines = [
          `Images\t${formatBytes(result.images_size)}\t-`,
          `Containers\t${formatBytes(result.containers_size)}\t-`,
          `Volumes\t${formatBytes(result.volumes_size)}\t-`,
          `Build Cache\t${formatBytes(result.build_cache_size)}\t-`,
          `Total\t${formatBytes(result.total_size)}\t-`,
        ];
        return lines.join("\n");
      } catch {
        return "Images\t--\t--\nContainers\t--\t--\nVolumes\t--\t--\nBuild Cache\t--\t--";
      }
    }

    if (command.includes("docker ps") && command.includes("status=running")) {
      try {
        const containers = await invoke<any[]>("get_containers", { all: false });
        if (containers.length === 0) {
          return "No running containers";
        }
        return containers
          .map((c: any) => {
            const name = c.names?.[0]?.replace(/^\//, "") || c.id?.slice(0, 12) || "unknown";
            const status = c.status || c.state || "unknown";
            return `${name}\t${status}`;
          })
          .join("\n");
      } catch {
        return "Unable to fetch container data";
      }
    }

    if (command.includes("docker system prune")) {
      try {
        const result = await invoke<any>("system_prune_cmd", { all: false });
        return result.output || "Prune completed";
      } catch (err: any) {
        throw new Error(err?.message || "Prune failed");
      }
    }

    return `Command output unavailable.\nCommand: ${command}`;
  }

  function formatBytes(bytes: number): string {
    if (bytes === 0) return "0 B";
    const k = 1024;
    const sizes = ["B", "KB", "MB", "GB", "TB"];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + " " + sizes[i];
  }

  function startAutoRefresh() {
    stopAutoRefresh();
    if (widgetConfig?.refreshInterval && widgetConfig.refreshInterval > 0) {
      refreshTimer = setInterval(fetchData, widgetConfig.refreshInterval);
    }
  }

  function stopAutoRefresh() {
    if (refreshTimer) {
      clearInterval(refreshTimer);
      refreshTimer = null;
    }
  }

  onMount(() => {
    fetchData();
    startAutoRefresh();
  });

  onDestroy(() => {
    stopAutoRefresh();
  });
</script>

<Card.Root class="{sizeClasses} overflow-hidden">
  <Card.Header class="pb-2">
    <div class="flex items-center justify-between">
      <Card.Title class="flex items-center gap-2 text-sm font-medium">
        {@const Icon = displayIcon}
        <Icon class="h-4 w-4 text-muted-foreground" />
        {widgetConfig?.title || plugin.name}
      </Card.Title>
      <div class="flex items-center gap-1">
        {#if widgetConfig?.refreshInterval}
          <Badge variant="outline" class="text-xs">
            {widgetConfig.refreshInterval / 1000}s
          </Badge>
        {/if}
        <Button
          variant="ghost"
          size="sm"
          class="h-7 w-7 p-0"
          onclick={fetchData}
          disabled={isLoading}
        >
          <RefreshCw class="h-3.5 w-3.5 {isLoading ? 'animate-spin' : ''}" />
        </Button>
      </div>
    </div>
    {#if lastRefreshed}
      <p class="text-xs text-muted-foreground">
        Updated {lastRefreshed.toLocaleTimeString()}
      </p>
    {/if}
  </Card.Header>

  <Card.Content>
    {#if error}
      <div class="flex items-center gap-2 rounded-md bg-destructive/10 p-3">
        <AlertCircle class="h-4 w-4 text-destructive" />
        <p class="text-xs text-destructive">{error}</p>
      </div>
    {:else if isLoading && data === null}
      <div class="flex items-center justify-center py-6">
        <RefreshCw class="h-5 w-5 animate-spin text-muted-foreground" />
      </div>
    {:else if widgetConfig?.displayType === "list"}
      <ScrollArea class="max-h-[200px]">
        <div class="space-y-1">
          {#each parsedLines as line, i}
            {@const parts = line.split("\t")}
            {#if parts.length >= 2}
              <div
                class="flex items-center justify-between rounded px-2 py-1.5 text-sm {i % 2 === 0
                  ? 'bg-muted/30'
                  : ''}"
              >
                <span class="font-medium">{parts[0]}</span>
                <span class="text-muted-foreground">
                  {parts.slice(1).join(" | ")}
                </span>
              </div>
            {:else}
              <div
                class="rounded px-2 py-1.5 text-sm {i % 2 === 0
                  ? 'bg-muted/30'
                  : ''}"
              >
                {line}
              </div>
            {/if}
          {/each}
          {#if parsedLines.length === 0}
            <p class="py-4 text-center text-xs text-muted-foreground">
              No data available
            </p>
          {/if}
        </div>
      </ScrollArea>
    {:else if widgetConfig?.displayType === "number"}
      <div class="flex flex-col items-center justify-center py-4">
        <span class="text-4xl font-bold tabular-nums">
          {numericValue !== null ? numericValue.toLocaleString() : "--"}
        </span>
        <span class="mt-1 text-xs text-muted-foreground">
          {widgetConfig.title}
        </span>
      </div>
    {:else if widgetConfig?.displayType === "chart"}
      <!-- Simple bar chart visualization from parsed lines -->
      <ScrollArea class="max-h-[200px]">
        <div class="space-y-2">
          {#each parsedLines as line}
            {@const parts = line.split("\t")}
            {@const label = parts[0] || line}
            {@const valueStr = parts[1] || ""}
            {@const valueMatch = valueStr.match(/[\d.]+/)}
            {@const barValue = valueMatch ? parseFloat(valueMatch[0]) : 0}
            {@const maxVal = Math.max(
              ...parsedLines.map((l) => {
                const p = l.split("\t")[1]?.match(/[\d.]+/);
                return p ? parseFloat(p[0]) : 0;
              }),
              1,
            )}
            <div class="space-y-0.5">
              <div class="flex items-center justify-between text-xs">
                <span>{label}</span>
                <span class="text-muted-foreground">{valueStr}</span>
              </div>
              <div class="h-2 w-full rounded-full bg-muted">
                <div
                  class="h-2 rounded-full bg-primary transition-all"
                  style="width: {Math.max((barValue / maxVal) * 100, 2)}%"
                ></div>
              </div>
            </div>
          {/each}
          {#if parsedLines.length === 0}
            <p class="py-4 text-center text-xs text-muted-foreground">
              No data available
            </p>
          {/if}
        </div>
      </ScrollArea>
    {:else}
      <!-- Text display -->
      <ScrollArea class="max-h-[200px]">
        <pre
          class="whitespace-pre-wrap rounded bg-muted/30 p-3 text-xs font-mono">{data ||
            "No data available"}</pre>
      </ScrollArea>
    {/if}
  </Card.Content>
</Card.Root>
