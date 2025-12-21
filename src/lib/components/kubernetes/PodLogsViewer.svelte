<script lang="ts">
import { onMount } from "svelte";
import {
  Terminal,
  Download,
  RefreshCw,
  Copy,
  AlertCircle,
} from "lucide-svelte";

import { Button } from "$lib/components/ui/button";
import { Badge } from "$lib/components/ui/badge";
import * as Sheet from "$lib/components/ui/sheet";
import * as Select from "$lib/components/ui/select";
import * as Alert from "$lib/components/ui/alert";
import { Skeleton } from "$lib/components/ui/skeleton";
import { ScrollArea } from "$lib/components/ui/scroll-area";

import { getK8sPodLogs } from "$lib/services/k8s-commands";
import type { K8sPod } from "$lib/types/kubernetes";
import { toast } from "svelte-sonner";

interface Props {
  pod: K8sPod;
  namespace: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

const { pod, namespace, open, onOpenChange }: Props = $props();

let logs = $state("");
let isLoading = $state(false);
let error = $state<string | null>(null);
let selectedContainer = $state<string | undefined>(undefined);
let tailLines = $state<string>("200");
let logsEndRef: HTMLDivElement | undefined = $state();

const containerNames = $derived(pod.containers.map((c) => c.name));

$effect(() => {
  if (open && pod) {
    if (containerNames.length > 0 && !selectedContainer) {
      selectedContainer = containerNames[0];
    }
    loadLogs();
  }
});

async function loadLogs() {
  isLoading = true;
  error = null;
  try {
    const tail = parseInt(tailLines, 10) || 200;
    logs = await getK8sPodLogs(
      namespace,
      pod.name,
      selectedContainer,
      tail,
    );
    // jump to newest once logs are painted
    requestAnimationFrame(() => {
      logsEndRef?.scrollIntoView({ behavior: "smooth" });
    });
  } catch (e: any) {
    error = typeof e === "string" ? e : e?.message || "Failed to load logs";
    logs = "";
  } finally {
    isLoading = false;
  }
}

function handleRefresh() {
  loadLogs();
}

function handleCopy() {
  if (logs) {
    navigator.clipboard.writeText(logs);
    toast.success("Logs copied to clipboard");
  }
}

function handleDownload() {
  if (!logs) return;
  const blob = new Blob([logs], { type: "text/plain" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `${pod.name}${selectedContainer ? `-${selectedContainer}` : ""}-logs.txt`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
  toast.success("Logs downloaded");
}
</script>

<Sheet.Root {open} onOpenChange={onOpenChange}>
  <Sheet.Content class="sm:max-w-[700px] flex flex-col">
    <Sheet.Header>
      <Sheet.Title class="flex items-center gap-2">
        <Terminal class="h-5 w-5" />
        Pod Logs: {pod.name}
      </Sheet.Title>
      <Sheet.Description>
        Viewing logs from namespace <Badge variant="outline" class="ml-1">{namespace}</Badge>
      </Sheet.Description>
    </Sheet.Header>

    <!-- Controls -->
    <div class="flex items-center gap-2 px-1 py-2 border-b">
      {#if containerNames.length > 1}
        <Select.Root type="single" bind:value={selectedContainer} onValueChange={() => loadLogs()}>
          <Select.Trigger class="w-[180px]">
            <span class="truncate">{selectedContainer || "Select container"}</span>
          </Select.Trigger>
          <Select.Content>
            {#each containerNames as name}
              <Select.Item value={name}>{name}</Select.Item>
            {/each}
          </Select.Content>
        </Select.Root>
      {:else if containerNames.length === 1}
        <Badge variant="secondary" class="text-xs">{containerNames[0]}</Badge>
      {/if}

      <Select.Root type="single" bind:value={tailLines} onValueChange={() => loadLogs()}>
        <Select.Trigger class="w-[120px]">
          <span>Last {tailLines}</span>
        </Select.Trigger>
        <Select.Content>
          <Select.Item value="50">Last 50</Select.Item>
          <Select.Item value="100">Last 100</Select.Item>
          <Select.Item value="200">Last 200</Select.Item>
          <Select.Item value="500">Last 500</Select.Item>
          <Select.Item value="1000">Last 1000</Select.Item>
        </Select.Content>
      </Select.Root>

      <div class="ml-auto flex items-center gap-1">
        <Button variant="ghost" size="icon" class="h-8 w-8" onclick={handleCopy} title="Copy logs">
          <Copy class="h-4 w-4" />
        </Button>
        <Button variant="ghost" size="icon" class="h-8 w-8" onclick={handleDownload} title="Download logs">
          <Download class="h-4 w-4" />
        </Button>
        <Button
          variant="ghost"
          size="icon"
          class="h-8 w-8"
          onclick={handleRefresh}
          disabled={isLoading}
          title="Refresh"
        >
          <RefreshCw class="h-4 w-4 {isLoading ? 'animate-spin' : ''}" />
        </Button>
      </div>
    </div>

    <!-- Logs Content -->
    <div class="flex-1 min-h-0">
      {#if error}
        <Alert.Root variant="destructive" class="m-4">
          <AlertCircle class="h-4 w-4" />
          <Alert.Title>Error</Alert.Title>
          <Alert.Description>{error}</Alert.Description>
        </Alert.Root>
      {:else if isLoading && !logs}
        <div class="p-4 space-y-2">
          {#each Array(8) as _}
            <Skeleton class="h-4 w-full" />
          {/each}
        </div>
      {:else if !logs}
        <div class="flex flex-col items-center justify-center h-full text-center p-4">
          <Terminal class="mb-4 h-10 w-10 text-muted-foreground/50" />
          <p class="text-sm text-muted-foreground">No logs available for this pod.</p>
        </div>
      {:else}
        <ScrollArea class="h-full">
          <pre class="p-4 text-xs font-mono whitespace-pre-wrap break-all leading-relaxed text-foreground/90">{logs}</pre>
          <div bind:this={logsEndRef}></div>
        </ScrollArea>
      {/if}
    </div>
  </Sheet.Content>
</Sheet.Root>
