<script lang="ts">
  import { onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import {
    Eye,
    EyeOff,
    RefreshCw,
    FileWarning,
    CheckCircle2,
  } from "lucide-svelte";
  import { Switch } from "$lib/components/ui/switch";
  import { Label } from "$lib/components/ui/label";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { Badge } from "$lib/components/ui/badge";
  import * as Card from "$lib/components/ui/card";
  import { toast } from "svelte-sonner";

  interface Props {
    projectName: string;
    filePath: string;
  }

  const { projectName, filePath }: Props = $props();

  let isWatching = $state(false);
  let autoRestart = $state(false);
  let isToggling = $state(false);
  let lastChangeTimestamp = $state<number | null>(null);
  let lastEventType = $state<string | null>(null);

  const lastChangeFormatted = $derived.by(() => {
    if (!lastChangeTimestamp) return null;
    return new Date(lastChangeTimestamp * 1000).toLocaleTimeString();
  });

  let unlisten: (() => void) | null = null;

  async function setupListener() {
    unlisten = await listen<{
      project_name: string;
      file_path: string;
      event_type: string;
      timestamp: number;
    }>("compose-file-changed", (event) => {
      if (event.payload.project_name !== projectName) return;

      lastChangeTimestamp = event.payload.timestamp;
      lastEventType = event.payload.event_type;

      if (event.payload.event_type === "modified") {
        toast.info(`Compose file changed for "${projectName}"`, {
          description: autoRestart
            ? "Services are being restarted..."
            : "Toggle auto-restart to apply changes automatically.",
        });
      } else if (event.payload.event_type === "restarted") {
        toast.success(`Services restarted for "${projectName}"`, {
          description: "Compose services have been updated with the new configuration.",
        });
      } else if (event.payload.event_type === "deleted") {
        toast.warning(`Compose file deleted for "${projectName}"`, {
          description: "The compose file could not be found.",
        });
      }
    });
  }

  setupListener();

  async function toggleWatch(checked: boolean) {
    isToggling = true;
    try {
      if (checked) {
        await invoke("start_compose_watch_cmd", {
          projectName,
          filePath,
          autoRestart,
        });
        isWatching = true;
        toast.success(`Started watching "${projectName}"`);
      } else {
        await invoke("stop_compose_watch_cmd", { projectName });
        isWatching = false;
        lastChangeTimestamp = null;
        lastEventType = null;
        toast.info(`Stopped watching "${projectName}"`);
      }
    } catch (err: any) {
      const msg = typeof err === "string" ? err : err.message || "Failed to toggle watch";
      toast.error(msg);
    } finally {
      isToggling = false;
    }
  }

  async function handleAutoRestartChange(checked: boolean | "indeterminate") {
    if (checked === "indeterminate") return;
    autoRestart = checked;

    // already watching? bounce it so the new setting takes effect
    if (isWatching) {
      try {
        await invoke("stop_compose_watch_cmd", { projectName });
        await invoke("start_compose_watch_cmd", {
          projectName,
          filePath,
          autoRestart,
        });
      } catch (err: any) {
        const msg = typeof err === "string" ? err : err.message || "Failed to update watch settings";
        toast.error(msg);
      }
    }
  }

  onDestroy(() => {
    if (unlisten) {
      unlisten();
    }
  });
</script>

<Card.Root class="border-dashed">
  <Card.Content class="p-4 space-y-3">
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-2">
        {#if isWatching}
          <Eye class="h-4 w-4 text-green-500" />
        {:else}
          <EyeOff class="h-4 w-4 text-muted-foreground" />
        {/if}
        <Label class="text-sm font-medium">File Watcher</Label>
      </div>
      <div class="flex items-center gap-2">
        {#if isWatching}
          <Badge variant="default" class="gap-1 text-xs">
            <span class="h-1.5 w-1.5 rounded-full bg-green-400 animate-pulse"></span>
            Watching
          </Badge>
        {:else}
          <Badge variant="secondary" class="text-xs">Idle</Badge>
        {/if}
        {#if isToggling}
          <RefreshCw class="h-4 w-4 animate-spin text-muted-foreground" />
        {:else}
          <Switch
            checked={isWatching}
            onCheckedChange={toggleWatch}
          />
        {/if}
      </div>
    </div>

    <div class="flex items-center gap-2 pl-6">
      <Checkbox
        checked={autoRestart}
        onCheckedChange={handleAutoRestartChange}
        id="auto-restart-{projectName}"
      />
      <Label for="auto-restart-{projectName}" class="text-xs text-muted-foreground cursor-pointer">
        Auto-restart services on file change
      </Label>
    </div>

    {#if lastChangeTimestamp}
      <div class="flex items-center gap-2 pl-6 text-xs text-muted-foreground">
        {#if lastEventType === "modified"}
          <FileWarning class="h-3 w-3 text-yellow-500" />
          <span>File modified at {lastChangeFormatted}</span>
        {:else if lastEventType === "restarted"}
          <CheckCircle2 class="h-3 w-3 text-green-500" />
          <span>Services restarted at {lastChangeFormatted}</span>
        {:else if lastEventType === "deleted"}
          <FileWarning class="h-3 w-3 text-red-500" />
          <span>File deleted at {lastChangeFormatted}</span>
        {/if}
      </div>
    {/if}

    <div class="pl-6">
      <p class="text-xs text-muted-foreground font-mono truncate" title={filePath}>
        {filePath}
      </p>
    </div>
  </Card.Content>
</Card.Root>
