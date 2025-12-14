<script lang="ts">
  import { onMount } from "svelte";
  import {
    ScrollText,
    Download,
    RefreshCw,
    Search,
    Copy,
    ArrowDown,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import * as Sheet from "$lib/components/ui/sheet";
  import { Separator } from "$lib/components/ui/separator";
  import { Skeleton } from "$lib/components/ui/skeleton";
  import * as Alert from "$lib/components/ui/alert";

  import { getServiceLogs } from "$lib/services/swarm-commands";
  import { toast } from "svelte-sonner";

  interface Props {
    serviceId: string;
    serviceName: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { serviceId, serviceName, open, onOpenChange }: Props = $props();

  let logs = $state<string[]>([]);
  let isLoading = $state(false);
  let error = $state<string | null>(null);
  let searchTerm = $state("");
  let tailLines = $state(200);
  let logsContainer: HTMLDivElement | undefined = $state();

  const filteredLogs = $derived(
    searchTerm
      ? logs.filter((line) =>
          line.toLowerCase().includes(searchTerm.toLowerCase())
        )
      : logs
  );

  async function fetchLogs() {
    try {
      isLoading = true;
      error = null;
      logs = await getServiceLogs(serviceId, tailLines);
    } catch (err: any) {
      console.error("Failed to fetch service logs:", err);
      error = typeof err === "string" ? err : err?.message || "Failed to fetch logs";
    } finally {
      isLoading = false;
    }
  }

  function scrollToBottom() {
    if (logsContainer) {
      logsContainer.scrollTop = logsContainer.scrollHeight;
    }
  }

  async function copyLogs() {
    try {
      const text = filteredLogs.join("\n");
      await navigator.clipboard.writeText(text);
      toast.success("Logs copied to clipboard");
    } catch {
      toast.error("Failed to copy logs");
    }
  }

  function downloadLogs() {
    const text = filteredLogs.join("\n");
    const blob = new Blob([text], { type: "text/plain" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${serviceName}-logs.txt`;
    a.click();
    URL.revokeObjectURL(url);
  }

  $effect(() => {
    if (open && serviceId) {
      fetchLogs();
    }
  });
</script>

<Sheet.Root {open} onOpenChange={onOpenChange}>
  <Sheet.Content side="right" class="w-[600px] sm:w-[800px] sm:max-w-none">
    <Sheet.Header>
      <Sheet.Title class="flex items-center gap-2">
        <ScrollText class="h-5 w-5" />
        Service Logs: {serviceName}
      </Sheet.Title>
      <Sheet.Description>
        Showing last {tailLines} log lines
      </Sheet.Description>
    </Sheet.Header>

    <div class="flex flex-col h-[calc(100vh-10rem)] mt-4">
      <!-- Toolbar -->
      <div class="flex items-center gap-2 mb-3">
        <div class="relative flex-1">
          <Search class="absolute left-2.5 top-2.5 h-4 w-4 text-muted-foreground" />
          <Input
            placeholder="Filter logs..."
            bind:value={searchTerm}
            class="pl-9"
          />
        </div>
        <Button variant="outline" size="icon" onclick={fetchLogs} title="Refresh">
          <RefreshCw class="h-4 w-4 {isLoading ? 'animate-spin' : ''}" />
        </Button>
        <Button variant="outline" size="icon" onclick={copyLogs} title="Copy logs">
          <Copy class="h-4 w-4" />
        </Button>
        <Button variant="outline" size="icon" onclick={downloadLogs} title="Download logs">
          <Download class="h-4 w-4" />
        </Button>
        <Button variant="outline" size="icon" onclick={scrollToBottom} title="Scroll to bottom">
          <ArrowDown class="h-4 w-4" />
        </Button>
      </div>

      {#if searchTerm}
        <div class="mb-2">
          <Badge variant="secondary">
            {filteredLogs.length} / {logs.length} lines matching
          </Badge>
        </div>
      {/if}

      <Separator />

      <!-- Logs Content -->
      <div
        bind:this={logsContainer}
        class="flex-1 overflow-auto mt-2 bg-muted/50 rounded-md p-3 font-mono text-xs leading-relaxed"
      >
        {#if isLoading}
          <div class="space-y-1">
            {#each Array(10) as _}
              <Skeleton class="h-4 w-full" />
            {/each}
          </div>
        {:else if error}
          <Alert.Root variant="destructive">
            <Alert.Title>Error</Alert.Title>
            <Alert.Description>{error}</Alert.Description>
          </Alert.Root>
        {:else if filteredLogs.length === 0}
          <div class="flex flex-col items-center justify-center py-8 text-muted-foreground">
            <ScrollText class="h-8 w-8 mb-2 opacity-50" />
            <p>{searchTerm ? "No matching log lines" : "No logs available"}</p>
          </div>
        {:else}
          {#each filteredLogs as line, i}
            <div class="hover:bg-muted py-0.5 whitespace-pre-wrap break-all">{line}</div>
          {/each}
        {/if}
      </div>
    </div>
  </Sheet.Content>
</Sheet.Root>
