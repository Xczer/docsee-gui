<script lang="ts">
  import {
    Tag,
    RefreshCw,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";

  import { tagImage } from "$lib/services/tauri-commands";
  import { imagesStore } from "$lib/stores/images.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    imageId: string;
    imageName: string;
  }

  let { open, onOpenChange, imageId, imageName }: Props = $props();

  let repo = $state("");
  let tag = $state("");
  let isTagging = $state(false);
  let tagError = $state<string | null>(null);

  const effectiveTag = $derived(tag.trim() || "latest");
  const canTag = $derived(repo.trim().length > 0 && !isTagging);

  async function handleTag() {
    if (!canTag) return;

    try {
      isTagging = true;
      tagError = null;

      await tagImage(imageId, repo.trim(), effectiveTag);

      toast.success(`Successfully tagged as ${repo.trim()}:${effectiveTag}`);
      await imagesStore.loadImages(true);

      repo = "";
      tag = "";
      onOpenChange(false);
    } catch (err: any) {
      console.error("Failed to tag image:", err);
      tagError = typeof err === "string" ? err : err?.message || "Failed to tag image";
      toast.error(`Failed to tag image: ${tagError}`);
    } finally {
      isTagging = false;
    }
  }

  function handleCancel() {
    if (isTagging) return;
    repo = "";
    tag = "";
    tagError = null;
    onOpenChange(false);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && canTag) {
      handleTag();
    }
  }
</script>

<Dialog.Root {open} onOpenChange={(value) => { if (!isTagging) onOpenChange(value); }}>
  <Dialog.Content class="sm:max-w-[425px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Tag class="h-5 w-5" />
        Tag Image
      </Dialog.Title>
      <Dialog.Description>
        Add a new tag to the image <Badge variant="outline" class="font-mono text-xs">{imageName}</Badge>
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <div class="space-y-2">
        <Label for="tag-repo">Repository <span class="text-destructive">*</span></Label>
        <Input
          id="tag-repo"
          placeholder="e.g. myregistry/myimage"
          bind:value={repo}
          disabled={isTagging}
          onkeydown={handleKeydown}
        />
        <p class="text-xs text-muted-foreground">
          The repository name, optionally with registry prefix
        </p>
      </div>

      <div class="space-y-2">
        <Label for="tag-name">Tag</Label>
        <Input
          id="tag-name"
          placeholder="latest"
          bind:value={tag}
          disabled={isTagging}
          onkeydown={handleKeydown}
        />
        <p class="text-xs text-muted-foreground">
          Defaults to <Badge variant="outline" class="text-xs font-mono px-1 py-0">latest</Badge> if not specified
        </p>
      </div>

      {#if repo.trim()}
        <div class="rounded-md bg-muted p-3">
          <p class="text-xs text-muted-foreground mb-1">Will tag as:</p>
          <p class="font-mono text-sm font-medium">{repo.trim()}:{effectiveTag}</p>
        </div>
      {/if}

      {#if tagError}
        <div class="rounded-md bg-destructive/10 border border-destructive/20 p-3">
          <p class="text-sm text-destructive">{tagError}</p>
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={handleCancel} disabled={isTagging}>
        Cancel
      </Button>
      <Button onclick={handleTag} disabled={!canTag}>
        {#if isTagging}
          <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          Tagging...
        {:else}
          <Tag class="mr-2 h-4 w-4" />
          Tag Image
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
