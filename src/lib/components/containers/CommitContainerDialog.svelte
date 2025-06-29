<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { commitContainer } from "$lib/services/tauri-commands";
  import { Save } from "lucide-svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    containerId: string;
    containerName: string;
  }

  const { open, onOpenChange, containerId, containerName }: Props = $props();

  let repo = $state("");
  let tag = $state("latest");
  let comment = $state("");
  let author = $state("");
  let isCommitting = $state(false);

  function resetForm() {
    repo = "";
    tag = "latest";
    comment = "";
    author = "";
  }

  async function handleCommit() {
    if (!repo.trim()) {
      toast.error("Repository name is required");
      return;
    }

    try {
      isCommitting = true;
      const imageId = await commitContainer(
        containerId,
        repo.trim(),
        tag.trim() || "latest",
        comment.trim(),
        author.trim(),
      );
      toast.success(`Container committed as image ${repo}:${tag} (${imageId.substring(0, 12)})`);
      resetForm();
      onOpenChange(false);
    } catch (error: any) {
      console.error("Failed to commit container:", error);
      toast.error(`Failed to commit container: ${typeof error === "string" ? error : error.message}`);
    } finally {
      isCommitting = false;
    }
  }
</script>

<Dialog.Root {open} {onOpenChange}>
  <Dialog.Content class="max-w-md">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Save class="h-5 w-5" />
        Commit to Image
      </Dialog.Title>
      <Dialog.Description>
        Create a new image from container <strong>{containerName}</strong>
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4">
      <div class="space-y-2">
        <Label for="commit-repo">Repository</Label>
        <Input
          id="commit-repo"
          placeholder="e.g. my-app"
          bind:value={repo}
        />
      </div>

      <div class="space-y-2">
        <Label for="commit-tag">Tag</Label>
        <Input
          id="commit-tag"
          placeholder="latest"
          bind:value={tag}
        />
      </div>

      <div class="space-y-2">
        <Label for="commit-comment">Comment</Label>
        <Input
          id="commit-comment"
          placeholder="Optional commit message"
          bind:value={comment}
        />
      </div>

      <div class="space-y-2">
        <Label for="commit-author">Author</Label>
        <Input
          id="commit-author"
          placeholder="e.g. John Doe <john@example.com>"
          bind:value={author}
        />
      </div>
    </div>

    <Dialog.Footer class="flex gap-2">
      <Button
        variant="outline"
        onclick={() => {
          resetForm();
          onOpenChange(false);
        }}
      >
        Cancel
      </Button>
      <Button
        onclick={handleCommit}
        disabled={isCommitting || !repo.trim()}
      >
        {#if isCommitting}
          Committing...
        {:else}
          <Save class="mr-2 h-4 w-4" />
          Commit
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
