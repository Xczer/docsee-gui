<script lang="ts">
  import { FolderOpen, Upload, RefreshCw, CheckCircle2 } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Label } from "$lib/components/ui/label";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { Separator } from "$lib/components/ui/separator";
  import { loadImage } from "$lib/services/tauri-commands";
  import { open as openFileDialog } from "@tauri-apps/plugin-dialog";
  import { imagesStore } from "$lib/stores/images.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  let isLoading = $state(false);
  let loadError = $state<string | null>(null);
  let loadComplete = $state(false);
  let selectedPath = $state<string | null>(null);
  let statusMessages = $state<string[]>([]);

  // wipe state each time it reopens, warna purana result dikhta hai
  $effect(() => {
    if (open) {
      isLoading = false;
      loadError = null;
      loadComplete = false;
      selectedPath = null;
      statusMessages = [];
    }
  });

  async function handleChooseFile() {
    try {
      const result = await openFileDialog({
        multiple: false,
        filters: [
          {
            name: "Docker Image Archive",
            extensions: ["tar", "tar.gz", "tgz"],
          },
        ],
      });
      if (result) {
        selectedPath = typeof result === "string" ? result : result;
      }
    } catch (err: any) {
      console.error("File picker error:", err);
    }
  }

  async function handleLoad() {
    if (!selectedPath || isLoading) return;

    try {
      isLoading = true;
      loadError = null;
      loadComplete = false;
      statusMessages = [];

      const messages = await loadImage(selectedPath);
      statusMessages = messages;
      loadComplete = true;
      toast.success("Image loaded successfully");
      await imagesStore.loadImages(true);
    } catch (err: any) {
      console.error("Failed to load image:", err);
      loadError = typeof err === "string" ? err : err?.message || "Failed to load image";
      toast.error(`Load failed: ${loadError}`);
    } finally {
      isLoading = false;
    }
  }

  const fileName = $derived(
    selectedPath ? selectedPath.split("/").pop() || selectedPath : null
  );
</script>

<Dialog.Root {open} onOpenChange={(value) => { if (!isLoading) onOpenChange(value); }}>
  <Dialog.Content class="sm:max-w-[475px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Upload class="h-5 w-5" />
        Load Image
      </Dialog.Title>
      <Dialog.Description>
        Import a Docker image from a tar archive
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <!-- File picker -->
      <div class="space-y-2">
        <Label>Image Archive</Label>
        <div class="flex items-center gap-2">
          <Button
            variant="outline"
            class="flex-1 justify-start truncate"
            onclick={handleChooseFile}
            disabled={isLoading}
          >
            <FolderOpen class="mr-2 h-4 w-4 shrink-0" />
            {#if fileName}
              <span class="font-mono text-xs truncate">{fileName}</span>
            {:else}
              Choose file...
            {/if}
          </Button>
        </div>
        {#if selectedPath}
          <p class="text-xs text-muted-foreground font-mono break-all">{selectedPath}</p>
        {:else}
          <p class="text-xs text-muted-foreground">
            Select a .tar or .tar.gz archive containing a Docker image
          </p>
        {/if}
      </div>

      <!-- Status messages -->
      {#if statusMessages.length > 0 || loadError || loadComplete}
        <Separator />
        <div class="space-y-2">
          <Label class="flex items-center gap-2">
            {#if loadComplete}
              <CheckCircle2 class="h-4 w-4 text-green-500" />
              Load Complete
            {:else}
              Status
            {/if}
          </Label>
          {#if loadError}
            <div class="rounded-md bg-destructive/10 border border-destructive/20 p-3">
              <p class="text-sm text-destructive">{loadError}</p>
            </div>
          {/if}
          {#if statusMessages.length > 0}
            <ScrollArea class="h-32 rounded-md border">
              <div class="p-3 space-y-1">
                {#each statusMessages as msg}
                  <p class="text-xs font-mono text-muted-foreground">{msg}</p>
                {/each}
              </div>
            </ScrollArea>
          {/if}
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        onclick={() => { if (!isLoading) onOpenChange(false); }}
        disabled={isLoading}
      >
        {loadComplete ? "Close" : "Cancel"}
      </Button>
      {#if !loadComplete}
        <Button onclick={handleLoad} disabled={!selectedPath || isLoading}>
          {#if isLoading}
            <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
            Loading...
          {:else}
            <Upload class="mr-2 h-4 w-4" />
            Load
          {/if}
        </Button>
      {/if}
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
