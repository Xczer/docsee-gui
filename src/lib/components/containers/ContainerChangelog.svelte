<script lang="ts">
  import {
    History,
    Play,
    Square,
    RefreshCw,
    Plus,
    Trash2,
    Settings,
    ArrowUpCircle,
    Filter,
    X,
    Clock,
    AlertCircle,
  } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Card from "$lib/components/ui/card";
  import * as Alert from "$lib/components/ui/alert";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { Separator } from "$lib/components/ui/separator";
  import { changelogStore, type ChangelogEntry } from "$lib/stores/changelog.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    containerId: string;
    containerName: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { containerId, containerName, open, onOpenChange }: Props = $props();

  let activeFilter = $state<ChangelogEntry["type"] | "all">("all");

  const entries = $derived(changelogStore.getEntriesForContainer(containerId));

  const filteredEntries = $derived.by(() => {
    if (activeFilter === "all") return entries;
    return entries.filter((e) => e.type === activeFilter);
  });

  const typeCounts = $derived(changelogStore.getTypeCounts(containerId));

  const filterOptions: Array<{ value: ChangelogEntry["type"] | "all"; label: string }> = [
    { value: "all", label: "All" },
    { value: "created", label: "Created" },
    { value: "started", label: "Started" },
    { value: "stopped", label: "Stopped" },
    { value: "restarted", label: "Restarted" },
    { value: "config_changed", label: "Config" },
    { value: "image_updated", label: "Updated" },
    { value: "removed", label: "Removed" },
  ];

  function getTypeIcon(type: ChangelogEntry["type"]) {
    switch (type) {
      case "created":
        return Plus;
      case "started":
        return Play;
      case "stopped":
        return Square;
      case "restarted":
        return RefreshCw;
      case "config_changed":
        return Settings;
      case "image_updated":
        return ArrowUpCircle;
      case "removed":
        return Trash2;
      default:
        return Clock;
    }
  }

  function getTypeColor(type: ChangelogEntry["type"]): string {
    switch (type) {
      case "created":
      case "started":
        return "text-green-500";
      case "stopped":
      case "removed":
        return "text-red-500";
      case "restarted":
        return "text-orange-500";
      case "config_changed":
        return "text-blue-500";
      case "image_updated":
        return "text-yellow-500";
      default:
        return "text-muted-foreground";
    }
  }

  function getTypeBadgeVariant(
    type: ChangelogEntry["type"],
  ): "default" | "secondary" | "destructive" | "outline" {
    switch (type) {
      case "created":
      case "started":
        return "default";
      case "stopped":
      case "removed":
        return "destructive";
      default:
        return "secondary";
    }
  }

  function formatTimestamp(ts: number): string {
    const date = new Date(ts);
    const now = new Date();
    const diffMs = now.getTime() - date.getTime();
    const diffSec = Math.floor(diffMs / 1000);

    if (diffSec < 60) return "Just now";
    if (diffSec < 3600) return `${Math.floor(diffSec / 60)}m ago`;
    if (diffSec < 86400) return `${Math.floor(diffSec / 3600)}h ago`;
    if (diffSec < 604800) return `${Math.floor(diffSec / 86400)}d ago`;

    return date.toLocaleDateString(undefined, {
      month: "short",
      day: "numeric",
      year: date.getFullYear() !== now.getFullYear() ? "numeric" : undefined,
    });
  }

  function formatFullTimestamp(ts: number): string {
    return new Date(ts).toLocaleString();
  }

  function handleClearHistory() {
    changelogStore.clearContainer(containerId);
    toast.success("Changelog cleared for " + containerName);
  }
</script>

<Sheet.Root {open} {onOpenChange}>
  <Sheet.Content side="right" class="w-full sm:max-w-xl flex flex-col">
    <Sheet.Header class="space-y-4 flex-shrink-0">
      <div class="flex items-center justify-between">
        <div class="space-y-1">
          <Sheet.Title class="flex items-center gap-2">
            <History class="h-5 w-5" />
            Container Changelog
          </Sheet.Title>
          <Sheet.Description>
            Activity history for
            <span class="font-mono font-medium">{containerName}</span>
          </Sheet.Description>
        </div>

        {#if entries.length > 0}
          <Button variant="outline" size="sm" onclick={handleClearHistory}>
            <Trash2 class="mr-2 h-4 w-4" />
            Clear
          </Button>
        {/if}
      </div>

      <!-- Filter Buttons -->
      {#if entries.length > 0}
        <div class="flex flex-wrap gap-1.5">
          {#each filterOptions as option (option.value)}
            {@const count =
              option.value === "all" ? entries.length : typeCounts[option.value] || 0}
            {#if count > 0 || option.value === "all"}
              <Button
                variant={activeFilter === option.value ? "default" : "outline"}
                size="sm"
                class="h-7 text-xs"
                onclick={() => (activeFilter = option.value)}
              >
                {option.label}
                {#if count > 0}
                  <Badge
                    variant={activeFilter === option.value ? "secondary" : "outline"}
                    class="ml-1 h-4 min-w-[1rem] text-[10px] px-1"
                  >
                    {count}
                  </Badge>
                {/if}
              </Button>
            {/if}
          {/each}
        </div>
      {/if}
    </Sheet.Header>

    <div class="flex-1 min-h-0 mt-4">
      {#if entries.length === 0}
        <!-- Empty State -->
        <div class="flex flex-col items-center justify-center h-64 text-center">
          <History class="mb-4 h-12 w-12 text-muted-foreground/50" />
          <h3 class="mb-2 text-lg font-semibold">No Activity Recorded</h3>
          <p class="text-sm text-muted-foreground max-w-md">
            Container actions will appear here as they happen. Start, stop,
            restart, and configuration changes are all tracked.
          </p>
        </div>
      {:else if filteredEntries.length === 0}
        <div class="flex flex-col items-center justify-center h-40 text-center">
          <Filter class="mb-2 h-8 w-8 text-muted-foreground/50" />
          <p class="text-sm text-muted-foreground">
            No entries match the selected filter
          </p>
          <Button
            variant="link"
            size="sm"
            class="mt-1"
            onclick={() => (activeFilter = "all")}
          >
            Show all entries
          </Button>
        </div>
      {:else}
        <ScrollArea class="h-full">
          <div class="space-y-0 pr-4">
            {#each filteredEntries as entry, i (entry.id)}
              {@const TypeIcon = getTypeIcon(entry.type)}
              {@const typeColor = getTypeColor(entry.type)}
              <div class="flex gap-3 pb-4 relative">
                <!-- Timeline line -->
                {#if i < filteredEntries.length - 1}
                  <div
                    class="absolute left-[13px] top-7 bottom-0 w-px bg-border"
                  ></div>
                {/if}

                <!-- Icon -->
                <div
                  class="flex-shrink-0 w-7 h-7 rounded-full border bg-background flex items-center justify-center z-10"
                >
                  <TypeIcon class="h-3.5 w-3.5 {typeColor}" />
                </div>

                <!-- Content -->
                <div class="flex-1 min-w-0 space-y-1">
                  <div class="flex items-center justify-between gap-2">
                    <div class="flex items-center gap-2 min-w-0">
                      <Badge variant={getTypeBadgeVariant(entry.type)} class="text-xs">
                        {entry.type.replace("_", " ")}
                      </Badge>
                    </div>
                    <span
                      class="text-xs text-muted-foreground flex-shrink-0"
                      title={formatFullTimestamp(entry.timestamp)}
                    >
                      {formatTimestamp(entry.timestamp)}
                    </span>
                  </div>

                  <p class="text-sm text-foreground">{entry.details}</p>

                  {#if entry.snapshot && Object.keys(entry.snapshot).length > 0}
                    <div class="mt-1 rounded border bg-muted/50 p-2 text-xs font-mono space-y-0.5">
                      {#each Object.entries(entry.snapshot) as [key, value] (key)}
                        <div class="flex gap-2">
                          <span class="text-muted-foreground">{key}:</span>
                          <span class="break-all">
                            {typeof value === "object"
                              ? JSON.stringify(value)
                              : String(value)}
                          </span>
                        </div>
                      {/each}
                    </div>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        </ScrollArea>
      {/if}
    </div>

    <!-- Footer summary -->
    {#if entries.length > 0}
      <div class="flex-shrink-0 pt-4 border-t mt-2">
        <p class="text-xs text-muted-foreground text-center">
          {filteredEntries.length}
          {filteredEntries.length === 1 ? "entry" : "entries"}
          {activeFilter !== "all" ? ` (filtered from ${entries.length} total)` : ""}
        </p>
      </div>
    {/if}
  </Sheet.Content>
</Sheet.Root>
