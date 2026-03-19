<!-- Container Filesystem Diff Viewer -->
<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Badge } from "$lib/components/ui/badge";
  import { getContainerDiff, type ContainerFsChange } from "$lib/services/tauri-commands";
  import { FilePlus, FileX, FilePen, RefreshCw } from "lucide-svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    containerId: string;
    containerName: string;
  }

  const { open, onOpenChange, containerId, containerName }: Props = $props();

  let changes = $state<ContainerFsChange[]>([]);
  let loading = $state(false);
  let filter = $state<string>("all");

  const filteredChanges = $derived(
    filter === "all" ? changes : changes.filter(c => c.kind.toLowerCase() === filter)
  );

  const counts = $derived({
    added: changes.filter(c => c.kind === "Added").length,
    modified: changes.filter(c => c.kind === "Modified").length,
    deleted: changes.filter(c => c.kind === "Deleted").length,
  });

  async function loadDiff() {
    loading = true;
    try {
      changes = await getContainerDiff(containerId);
    } catch (e: any) {
      toast.error(`Failed to get filesystem diff: ${e}`);
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    if (open) loadDiff();
  });

  function kindColor(kind: string) {
    if (kind === "Added") return "text-green-500";
    if (kind === "Deleted") return "text-red-500";
    return "text-yellow-500";
  }

  function kindIcon(kind: string) {
    if (kind === "Added") return FilePlus;
    if (kind === "Deleted") return FileX;
    return FilePen;
  }

  function kindBadgeVariant(kind: string): "default" | "secondary" | "destructive" | "outline" {
    if (kind === "Added") return "default";
    if (kind === "Deleted") return "destructive";
    return "secondary";
  }
</script>

<Dialog.Root {open} onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-2xl max-h-[80vh] flex flex-col">
    <Dialog.Header>
      <Dialog.Title>Filesystem Changes — {containerName}</Dialog.Title>
      <Dialog.Description>
        Files changed since the container was created from its image
      </Dialog.Description>
    </Dialog.Header>

    <div class="flex items-center gap-2 my-2">
      <button
        class="px-3 py-1 rounded text-sm {filter === 'all' ? 'bg-primary text-primary-foreground' : 'bg-muted'}"
        onclick={() => filter = "all"}
      >All ({changes.length})</button>
      <button
        class="px-3 py-1 rounded text-sm {filter === 'added' ? 'bg-green-600 text-white' : 'bg-muted'}"
        onclick={() => filter = "added"}
      >Added ({counts.added})</button>
      <button
        class="px-3 py-1 rounded text-sm {filter === 'modified' ? 'bg-yellow-600 text-white' : 'bg-muted'}"
        onclick={() => filter = "modified"}
      >Modified ({counts.modified})</button>
      <button
        class="px-3 py-1 rounded text-sm {filter === 'deleted' ? 'bg-red-600 text-white' : 'bg-muted'}"
        onclick={() => filter = "deleted"}
      >Deleted ({counts.deleted})</button>
      <Button variant="ghost" size="sm" onclick={loadDiff} disabled={loading} class="ml-auto">
        <RefreshCw class="h-4 w-4 {loading ? 'animate-spin' : ''}" />
      </Button>
    </div>

    <div class="flex-1 overflow-y-auto border rounded-md">
      {#if loading}
        <div class="flex items-center justify-center h-32 text-muted-foreground">
          <RefreshCw class="h-5 w-5 animate-spin mr-2" />
          Loading filesystem changes...
        </div>
      {:else if filteredChanges.length === 0}
        <div class="flex items-center justify-center h-32 text-muted-foreground">
          No filesystem changes found
        </div>
      {:else}
        <div class="divide-y">
          {#each filteredChanges as change}
            {@const Icon = kindIcon(change.kind)}
            <div class="flex items-center gap-2 px-3 py-2 hover:bg-muted/50 text-sm font-mono">
              <Icon class="h-4 w-4 flex-shrink-0 {kindColor(change.kind)}" />
              <span class="flex-1 truncate" title={change.path}>{change.path}</span>
              <Badge variant={kindBadgeVariant(change.kind)} class="text-xs">{change.kind}</Badge>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => onOpenChange(false)}>Close</Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
