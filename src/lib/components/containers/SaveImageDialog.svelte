<script lang="ts">
  import { Download, RefreshCw, CheckCircle2 } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Label } from "$lib/components/ui/label";
  import { saveImage } from "$lib/services/tauri-commands";
  import { save } from "@tauri-apps/plugin-dialog";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    imageRef: string;
    imageName: string;
  }

  let { open, onOpenChange, imageRef, imageName }: Props = $props();

  let isSaving = $state(false);
  let saveError = $state<string | null>(null);
  let saveComplete = $state(false);
  let selectedPath = $state<string | null>(null);

  // wipe stale state each time it reopens
  $effect(() => {
    if (open) {
      isSaving = false;
      saveError = null;
      saveComplete = false;
      selectedPath = null;
    }
  });

  async function handleChooseFile() {
    try {
      const defaultName = imageName.replace(/[/:]/g, "_") + ".tar";
      const path = await save({
        defaultPath: defaultName,
        filters: [
          {
            name: "Tar Archive",
            extensions: ["tar"],
          },
        ],
      });
      if (path) {
        selectedPath = path;
      }
    } catch (err: any) {
      console.error("File picker error:", err);
    }
  }

  async function handleSave() {
    if (!selectedPath || isSaving) return;

    try {
      isSaving = true;
      saveError = null;
      saveComplete = false;

      await saveImage([imageRef], selectedPath);

      saveComplete = true;
      toast.success(`Image saved to ${selectedPath}`);
    } catch (err: any) {
      console.error("Failed to save image:", err);
      saveError = typeof err === "string" ? err : err?.message || "Failed to save image";
      toast.error(`Save failed: ${saveError}`);
    } finally {
      isSaving = false;
    }
  }
</script>

<Dialog.Root {open} onOpenChange={(value) => { if (!isSaving) onOpenChange(value); }}>
  <Dialog.Content class="sm:max-w-[425px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Download class="h-5 w-5" />
        Save Image
      </Dialog.Title>
      <Dialog.Description>
        Export <Badge variant="outline" class="font-mono text-xs">{imageName}</Badge> to a tar archive
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <!-- Image info -->
      <div class="rounded-md bg-muted p-3">
        <p class="text-xs text-muted-foreground mb-1">Image:</p>
        <p class="font-mono text-sm font-medium">{imageRef}</p>
      </div>

      <!-- File picker -->
      <div class="space-y-2">
        <Label>Output File</Label>
        <div class="flex items-center gap-2">
          <Button
            variant="outline"
            class="flex-1 justify-start font-mono text-xs truncate"
            onclick={handleChooseFile}
            disabled={isSaving}
          >
            {selectedPath || "Choose save location..."}
          </Button>
        </div>
        <p class="text-xs text-muted-foreground">
          Select where to save the .tar archive
        </p>
      </div>

      {#if saveComplete}
        <div class="rounded-md bg-green-500/10 border border-green-500/20 p-3 flex items-center gap-2">
          <CheckCircle2 class="h-4 w-4 text-green-500 shrink-0" />
          <div>
            <p class="text-sm font-medium text-green-700 dark:text-green-400">Image saved successfully</p>
            <p class="text-xs text-muted-foreground font-mono mt-1 break-all">{selectedPath}</p>
          </div>
        </div>
      {/if}

      {#if saveError}
        <div class="rounded-md bg-destructive/10 border border-destructive/20 p-3">
          <p class="text-sm text-destructive">{saveError}</p>
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        onclick={() => { if (!isSaving) onOpenChange(false); }}
        disabled={isSaving}
      >
        {saveComplete ? "Close" : "Cancel"}
      </Button>
      {#if !saveComplete}
        <Button onclick={handleSave} disabled={!selectedPath || isSaving}>
          {#if isSaving}
            <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
            Saving...
          {:else}
            <Download class="mr-2 h-4 w-4" />
            Save
          {/if}
        </Button>
      {/if}
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
