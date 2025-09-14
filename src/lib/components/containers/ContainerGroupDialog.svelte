<script lang="ts">
  import {
    FolderOpen,
    Check,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Badge } from "$lib/components/ui/badge";

  import { containerGroupsStore } from "$lib/stores/container-groups.svelte";
  import { containersStore } from "$lib/stores/containers.svelte";
  import type { ContainerGroup } from "$lib/types/container-group";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    editGroup?: ContainerGroup | null;
  }

  let { open, onOpenChange, editGroup = null }: Props = $props();

  const COLOR_OPTIONS = [
    { name: "Red", hex: "#ef4444" },
    { name: "Blue", hex: "#3b82f6" },
    { name: "Green", hex: "#22c55e" },
    { name: "Yellow", hex: "#eab308" },
    { name: "Purple", hex: "#a855f7" },
    { name: "Pink", hex: "#ec4899" },
    { name: "Orange", hex: "#f97316" },
    { name: "Teal", hex: "#14b8a6" },
  ];

  let name = $state("");
  let selectedColor = $state(COLOR_OPTIONS[0].hex);
  let selectedContainerIds = $state<Set<string>>(new Set());

  const isEditing = $derived(editGroup !== null);
  const canSave = $derived(name.trim().length > 0);
  const dialogTitle = $derived(isEditing ? "Edit Group" : "Create Group");
  const saveLabel = $derived(isEditing ? "Save Changes" : "Create Group");

  $effect(() => {
    if (open) {
      if (editGroup) {
        name = editGroup.name;
        selectedColor = editGroup.color;
        selectedContainerIds = new Set(editGroup.containerIds);
      } else {
        resetForm();
      }
    }
  });

  function toggleContainer(id: string) {
    const next = new Set(selectedContainerIds);
    if (next.has(id)) {
      next.delete(id);
    } else {
      next.add(id);
    }
    selectedContainerIds = next;
  }

  function handleSave() {
    if (!canSave) return;

    const trimmedName = name.trim();
    const containerIds = Array.from(selectedContainerIds);

    if (isEditing && editGroup) {
      containerGroupsStore.updateGroup(editGroup.id, {
        name: trimmedName,
        color: selectedColor,
        containerIds,
      });
      toast.success(`Group "${trimmedName}" updated`);
    } else {
      const id = containerGroupsStore.addGroup(trimmedName, selectedColor);
      for (const cid of containerIds) {
        containerGroupsStore.addContainerToGroup(id, cid);
      }
      toast.success(`Group "${trimmedName}" created`);
    }

    resetForm();
    onOpenChange(false);
  }

  function handleCancel() {
    resetForm();
    onOpenChange(false);
  }

  function resetForm() {
    name = "";
    selectedColor = COLOR_OPTIONS[0].hex;
    selectedContainerIds = new Set();
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && canSave) {
      handleSave();
    }
  }

  function getContainerDisplayName(container: { names: string[]; id: string }): string {
    if (container.names.length > 0) {
      return container.names[0].replace(/^\//, "");
    }
    return container.id.slice(0, 12);
  }
</script>

<Dialog.Root {open} {onOpenChange}>
  <Dialog.Content class="sm:max-w-[525px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <FolderOpen class="h-5 w-5" />
        {dialogTitle}
      </Dialog.Title>
      <Dialog.Description>
        {#if isEditing}
          Update the group name, color, or assigned containers.
        {:else}
          Create a group to organize your containers together.
        {/if}
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <!-- Group name -->
      <div class="space-y-2">
        <Label for="group-name">Group Name <span class="text-destructive">*</span></Label>
        <Input
          id="group-name"
          placeholder="e.g. Production, Dev Stack"
          bind:value={name}
          onkeydown={handleKeydown}
        />
      </div>

      <!-- Color picker -->
      <div class="space-y-2">
        <Label>Color</Label>
        <div class="flex flex-wrap gap-2">
          {#each COLOR_OPTIONS as colorOption}
            <button
              type="button"
              class="relative h-8 w-8 rounded-full border-2 transition-all focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2"
              style="background-color: {colorOption.hex}; border-color: {selectedColor === colorOption.hex ? 'white' : colorOption.hex};"
              title={colorOption.name}
              onclick={() => (selectedColor = colorOption.hex)}
            >
              {#if selectedColor === colorOption.hex}
                <Check class="absolute inset-0 m-auto h-4 w-4 text-white" />
              {/if}
            </button>
          {/each}
        </div>
      </div>

      <!-- Container multi-select -->
      <div class="space-y-2">
        <Label>Containers</Label>
        <div class="max-h-48 overflow-y-auto rounded-md border p-2 space-y-1">
          {#if containersStore.containers.length === 0}
            <p class="text-sm text-muted-foreground py-2 text-center">No containers available</p>
          {:else}
            {#each containersStore.containers as container}
              {@const displayName = getContainerDisplayName(container)}
              {@const isSelected = selectedContainerIds.has(container.id)}
              <button
                type="button"
                class="flex w-full items-center gap-2 rounded px-2 py-1.5 text-left text-sm transition-colors hover:bg-muted"
                class:bg-muted={isSelected}
                onclick={() => toggleContainer(container.id)}
              >
                <div
                  class="flex h-4 w-4 shrink-0 items-center justify-center rounded border"
                  class:bg-primary={isSelected}
                  class:border-primary={isSelected}
                >
                  {#if isSelected}
                    <Check class="h-3 w-3 text-primary-foreground" />
                  {/if}
                </div>
                <span class="flex-1 truncate">{displayName}</span>
                <Badge variant={container.state === "running" ? "default" : "secondary"} class="text-xs">
                  {container.state}
                </Badge>
              </button>
            {/each}
          {/if}
        </div>
        {#if selectedContainerIds.size > 0}
          <p class="text-xs text-muted-foreground">
            {selectedContainerIds.size} container{selectedContainerIds.size !== 1 ? "s" : ""} selected
          </p>
        {/if}
      </div>
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={handleCancel}>
        Cancel
      </Button>
      <Button onclick={handleSave} disabled={!canSave}>
        <FolderOpen class="mr-2 h-4 w-4" />
        {saveLabel}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
