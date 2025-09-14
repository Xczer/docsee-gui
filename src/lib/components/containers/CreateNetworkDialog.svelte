<script lang="ts">
  import {
    Network,
    RefreshCw,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import * as Select from "$lib/components/ui/select";

  import { createNetwork } from "$lib/services/tauri-commands";
  import { networksStore } from "$lib/stores/networks.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  let name = $state("");
  let driver = $state("bridge");
  let subnet = $state("");
  let gateway = $state("");
  let labelKey = $state("");
  let labelValue = $state("");
  let labels = $state<Record<string, string>>({});
  let isCreating = $state(false);
  let createError = $state<string | null>(null);

  const canCreate = $derived(name.trim().length > 0 && !isCreating);

  function addLabel() {
    if (labelKey.trim()) {
      labels = { ...labels, [labelKey.trim()]: labelValue.trim() };
      labelKey = "";
      labelValue = "";
    }
  }

  function removeLabel(key: string) {
    const newLabels = { ...labels };
    delete newLabels[key];
    labels = newLabels;
  }

  async function handleCreate() {
    if (!canCreate) return;

    try {
      isCreating = true;
      createError = null;

      await createNetwork({
        name: name.trim(),
        driver: driver || undefined,
        subnet: subnet.trim() || undefined,
        gateway: gateway.trim() || undefined,
        labels: Object.keys(labels).length > 0 ? labels : undefined,
      });

      toast.success(`Successfully created network "${name.trim()}"`);
      await networksStore.loadNetworks();

      resetForm();
      onOpenChange(false);
    } catch (err: any) {
      console.error("Failed to create network:", err);
      createError = typeof err === "string" ? err : err?.message || "Failed to create network";
      toast.error(`Failed to create network: ${createError}`);
    } finally {
      isCreating = false;
    }
  }

  function resetForm() {
    name = "";
    driver = "bridge";
    subnet = "";
    gateway = "";
    labelKey = "";
    labelValue = "";
    labels = {};
    createError = null;
  }

  function handleCancel() {
    if (isCreating) return;
    resetForm();
    onOpenChange(false);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && canCreate) {
      handleCreate();
    }
  }
</script>

<Dialog.Root {open} onOpenChange={(value) => { if (!isCreating) onOpenChange(value); }}>
  <Dialog.Content class="sm:max-w-[500px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Network class="h-5 w-5" />
        Create Network
      </Dialog.Title>
      <Dialog.Description>
        Create a new Docker network for container communication.
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <div class="space-y-2">
        <Label for="network-name">Network Name <span class="text-destructive">*</span></Label>
        <Input
          id="network-name"
          placeholder="e.g. my-network"
          bind:value={name}
          disabled={isCreating}
          onkeydown={handleKeydown}
        />
      </div>

      <div class="space-y-2">
        <Label for="network-driver">Driver</Label>
        <Select.Root type="single" bind:value={driver}>
          <Select.Trigger class="w-full">
            <span>{driver}</span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="bridge">bridge</Select.Item>
            <Select.Item value="overlay">overlay</Select.Item>
            <Select.Item value="host">host</Select.Item>
            <Select.Item value="macvlan">macvlan</Select.Item>
            <Select.Item value="none">none</Select.Item>
          </Select.Content>
        </Select.Root>
      </div>

      <div class="space-y-2">
        <Label for="network-subnet">Subnet</Label>
        <Input
          id="network-subnet"
          placeholder="e.g. 172.20.0.0/16"
          bind:value={subnet}
          disabled={isCreating}
        />
      </div>

      <div class="space-y-2">
        <Label for="network-gateway">Gateway</Label>
        <Input
          id="network-gateway"
          placeholder="e.g. 172.20.0.1"
          bind:value={gateway}
          disabled={isCreating}
        />
      </div>

      <div class="space-y-2">
        <Label>Labels</Label>
        <div class="flex gap-2">
          <Input
            placeholder="Key"
            bind:value={labelKey}
            disabled={isCreating}
            class="flex-1"
          />
          <Input
            placeholder="Value"
            bind:value={labelValue}
            disabled={isCreating}
            class="flex-1"
          />
          <Button variant="outline" size="sm" onclick={addLabel} disabled={!labelKey.trim() || isCreating}>
            Add
          </Button>
        </div>
        {#if Object.keys(labels).length > 0}
          <div class="space-y-1 mt-2">
            {#each Object.entries(labels) as [key, value]}
              <div class="flex items-center gap-2 text-sm bg-muted rounded px-2 py-1">
                <span class="font-mono flex-1">{key}={value}</span>
                <Button variant="ghost" size="sm" class="h-6 px-1" onclick={() => removeLabel(key)}>
                  &times;
                </Button>
              </div>
            {/each}
          </div>
        {/if}
      </div>

      {#if createError}
        <div class="rounded-md bg-destructive/10 border border-destructive/20 p-3">
          <p class="text-sm text-destructive">{createError}</p>
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={handleCancel} disabled={isCreating}>
        Cancel
      </Button>
      <Button onclick={handleCreate} disabled={!canCreate}>
        {#if isCreating}
          <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          Creating...
        {:else}
          <Network class="mr-2 h-4 w-4" />
          Create Network
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
