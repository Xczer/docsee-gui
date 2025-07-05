<script lang="ts">
  import {
    Download,
    RefreshCw,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";

  import { pullImage } from "$lib/services/tauri-commands";
  import { imagesStore } from "$lib/stores/images.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  let imageName = $state("");
  let imageTag = $state("");
  let isPulling = $state(false);
  let pullError = $state<string | null>(null);

  const effectiveTag = $derived(imageTag.trim() || "latest");
  const canPull = $derived(imageName.trim().length > 0 && !isPulling);

  async function handlePull() {
    if (!canPull) return;

    try {
      isPulling = true;
      pullError = null;

      await pullImage(imageName.trim(), effectiveTag);

      toast.success(`Successfully pulled ${imageName.trim()}:${effectiveTag}`);

      await imagesStore.loadImages(true);

      imageName = "";
      imageTag = "";
      onOpenChange(false);
    } catch (err: any) {
      console.error("Failed to pull image:", err);
      pullError = typeof err === "string" ? err : err?.message || "Failed to pull image";
      toast.error(`Failed to pull image: ${pullError}`);
    } finally {
      isPulling = false;
    }
  }

  function handleCancel() {
    if (isPulling) return;
    imageName = "";
    imageTag = "";
    pullError = null;
    onOpenChange(false);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && canPull) {
      handlePull();
    }
  }
</script>

<Dialog.Root {open} onOpenChange={(value) => { if (!isPulling) onOpenChange(value); }}>
  <Dialog.Content class="sm:max-w-[425px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Download class="h-5 w-5" />
        Pull Image
      </Dialog.Title>
      <Dialog.Description>
        Pull a Docker image from a registry. The image will be downloaded and made available locally.
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <!-- Image Name -->
      <div class="space-y-2">
        <Label for="image-name">Image Name <span class="text-destructive">*</span></Label>
        <Input
          id="image-name"
          placeholder="e.g. nginx, ubuntu, postgres"
          bind:value={imageName}
          disabled={isPulling}
          onkeydown={handleKeydown}
        />
        <p class="text-xs text-muted-foreground">
          The repository name, optionally with registry prefix (e.g. docker.io/library/nginx)
        </p>
      </div>

      <!-- Tag -->
      <div class="space-y-2">
        <Label for="image-tag">Tag</Label>
        <Input
          id="image-tag"
          placeholder="latest"
          bind:value={imageTag}
          disabled={isPulling}
          onkeydown={handleKeydown}
        />
        <p class="text-xs text-muted-foreground">
          Defaults to <Badge variant="outline" class="text-xs font-mono px-1 py-0">latest</Badge> if not specified
        </p>
      </div>

      <!-- Preview -->
      {#if imageName.trim()}
        <div class="rounded-md bg-muted p-3">
          <p class="text-xs text-muted-foreground mb-1">Will pull:</p>
          <p class="font-mono text-sm font-medium">{imageName.trim()}:{effectiveTag}</p>
        </div>
      {/if}

      <!-- Error -->
      {#if pullError}
        <div class="rounded-md bg-destructive/10 border border-destructive/20 p-3">
          <p class="text-sm text-destructive">{pullError}</p>
        </div>
      {/if}

      <!-- Pulling State -->
      {#if isPulling}
        <div class="flex items-center gap-3 rounded-md bg-muted p-3">
          <RefreshCw class="h-4 w-4 animate-spin text-muted-foreground" />
          <div>
            <p class="text-sm font-medium">Pulling image...</p>
            <p class="text-xs text-muted-foreground">This may take a while depending on the image size</p>
          </div>
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={handleCancel} disabled={isPulling}>
        Cancel
      </Button>
      <Button onclick={handlePull} disabled={!canPull}>
        {#if isPulling}
          <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          Pulling...
        {:else}
          <Download class="mr-2 h-4 w-4" />
          Pull Image
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
