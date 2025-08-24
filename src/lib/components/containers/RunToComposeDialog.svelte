<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Badge } from "$lib/components/ui/badge";
  import { Skeleton } from "$lib/components/ui/skeleton";
  import * as Alert from "$lib/components/ui/alert";
  import {
    FileCode,
    Copy,
    Download,
    AlertTriangle,
    RefreshCw,
    Check,
  } from "lucide-svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { toast } from "svelte-sonner";

  interface ComposeConversionResult {
    yaml: string;
    warnings: string[];
  }

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    containerId: string;
    containerName: string;
  }

  const { open, onOpenChange, containerId, containerName }: Props = $props();

  let isLoading = $state(false);
  let error = $state<string | null>(null);
  let result = $state<ComposeConversionResult | null>(null);
  let copied = $state(false);

  async function loadCompose() {
    if (isLoading) return;
    try {
      isLoading = true;
      error = null;
      result = await invoke<ComposeConversionResult>("container_to_compose_cmd", {
        containerId,
      });
    } catch (err: any) {
      console.error("Failed to convert container to compose:", err);
      error = typeof err === "string" ? err : err.message || "Conversion failed";
    } finally {
      isLoading = false;
    }
  }

  $effect(() => {
    if (open && containerId) {
      copied = false;
      loadCompose();
    }
  });

  async function copyToClipboard() {
    if (!result?.yaml) return;
    try {
      await navigator.clipboard.writeText(result.yaml);
      copied = true;
      toast.success("Copied to clipboard");
      setTimeout(() => (copied = false), 2000);
    } catch {
      toast.error("Failed to copy to clipboard");
    }
  }

  async function downloadFile() {
    if (!result?.yaml) return;
    try {
      const blob = new Blob([result.yaml], { type: "text/yaml" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "docker-compose.yml";
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
      toast.success("Downloaded docker-compose.yml");
    } catch {
      toast.error("Failed to download file");
    }
  }
</script>

<Dialog.Root {open} onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-2xl max-h-[85vh] flex flex-col">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <FileCode class="h-5 w-5" />
        Generate Docker Compose
      </Dialog.Title>
      <Dialog.Description>
        Convert <span class="font-mono font-medium">{containerName}</span> configuration to docker-compose YAML
      </Dialog.Description>
    </Dialog.Header>

    <div class="flex-1 min-h-0 overflow-y-auto space-y-4 py-2">
      {#if isLoading}
        <div class="space-y-3">
          <Skeleton class="h-4 w-3/4 rounded" />
          <Skeleton class="h-48 w-full rounded" />
          <Skeleton class="h-4 w-1/2 rounded" />
        </div>
      {:else if error}
        <Alert.Root variant="destructive">
          <AlertTriangle class="h-4 w-4" />
          <Alert.Title>Conversion Failed</Alert.Title>
          <Alert.Description>{error}</Alert.Description>
        </Alert.Root>
        <Button variant="outline" size="sm" onclick={loadCompose}>
          <RefreshCw class="mr-2 h-4 w-4" />
          Retry
        </Button>
      {:else if result}
        {#if result.warnings.length > 0}
          <div class="space-y-2">
            <div class="flex items-center gap-2 text-sm font-medium text-yellow-600 dark:text-yellow-400">
              <AlertTriangle class="h-4 w-4" />
              Warnings ({result.warnings.length})
            </div>
            <div class="space-y-1">
              {#each result.warnings as warning}
                <div class="flex items-start gap-2 rounded-md border border-yellow-200 bg-yellow-50 dark:border-yellow-900 dark:bg-yellow-950/30 px-3 py-2">
                  <Badge variant="outline" class="mt-0.5 shrink-0 text-yellow-700 dark:text-yellow-300 border-yellow-300 dark:border-yellow-700">
                    warn
                  </Badge>
                  <span class="text-sm text-yellow-800 dark:text-yellow-200">{warning}</span>
                </div>
              {/each}
            </div>
          </div>
        {/if}

        <!-- YAML Output -->
        <div class="relative">
          <div class="absolute right-2 top-2 z-10 flex gap-1">
            <Button
              variant="secondary"
              size="sm"
              onclick={copyToClipboard}
              class="h-7 text-xs"
            >
              {#if copied}
                <Check class="mr-1 h-3 w-3" />
                Copied
              {:else}
                <Copy class="mr-1 h-3 w-3" />
                Copy
              {/if}
            </Button>
          </div>
          <pre class="rounded-md border bg-muted p-4 pt-10 text-sm font-mono overflow-x-auto whitespace-pre max-h-[50vh] overflow-y-auto">{result.yaml}</pre>
        </div>
      {/if}
    </div>

    <Dialog.Footer class="flex gap-2 flex-shrink-0">
      <Button variant="outline" onclick={() => onOpenChange(false)}>Close</Button>
      {#if result && !error}
        <Button variant="outline" onclick={copyToClipboard}>
          <Copy class="mr-2 h-4 w-4" />
          Copy to Clipboard
        </Button>
        <Button onclick={downloadFile}>
          <Download class="mr-2 h-4 w-4" />
          Download
        </Button>
      {/if}
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
