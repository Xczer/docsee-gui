<script lang="ts">
  import {
    Variable,
    Plus,
    Trash2,
    RefreshCw,
    AlertTriangle,
    Save,
    Loader2,
    Search,
    X,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Table from "$lib/components/ui/table";
  import * as AlertDialog from "$lib/components/ui/alert-dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import * as Alert from "$lib/components/ui/alert";
  import { Skeleton } from "$lib/components/ui/skeleton";

  import {
    getContainerDetails,
    createContainer,
    startContainer,
    stopContainer,
    removeContainer,
    type CreateContainerConfig,
  } from "$lib/services/tauri-commands";
  import { containersStore } from "$lib/stores/containers.svelte";
  import type { ContainerInspect } from "$lib/types/container";
  import { toast } from "svelte-sonner";

  interface Props {
    containerId: string;
    containerName: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { containerId, containerName, open, onOpenChange }: Props = $props();

  interface EnvRow {
    key: string;
    value: string;
    original: boolean; // was it there before we started editing
  }

  let inspectData: ContainerInspect | null = $state(null);
  let envRows = $state<EnvRow[]>([]);
  let originalEnv = $state<string[]>([]);
  let isLoading = $state(false);
  let isApplying = $state(false);
  let error = $state<string | null>(null);
  let confirmDialogOpen = $state(false);
  // biome-ignore lint/style/useConst: svelte binding
  let searchTerm = $state("");

  // compare sorted current vs original so reordering doesnt count as a change
  const hasChanges = $derived.by(() => {
    const currentEnv = envRows
      .filter((r) => r.key.trim())
      .map((r) => `${r.key}=${r.value}`)
      .sort();
    const origSorted = [...originalEnv].sort();

    if (currentEnv.length !== origSorted.length) return true;
    return currentEnv.some((v, i) => v !== origSorted[i]);
  });

  const filteredRows = $derived.by(() => {
    if (!searchTerm.trim()) return envRows;
    const term = searchTerm.toLowerCase();
    return envRows.filter(
      (r) =>
        r.key.toLowerCase().includes(term) ||
        r.value.toLowerCase().includes(term),
    );
  });

  const validationErrors = $derived.by(() => {
    const errors: string[] = [];
    const keys = new Set<string>();

    for (const row of envRows) {
      if (!row.key.trim() && row.value.trim()) {
        errors.push("Some values have empty keys");
        break;
      }
      if (row.key.trim()) {
        if (keys.has(row.key)) {
          errors.push(`Duplicate key: ${row.key}`);
        }
        keys.add(row.key);
      }
    }

    return errors;
  });

  async function loadData() {
    if (isLoading) return;

    try {
      isLoading = true;
      error = null;

      const details = await getContainerDetails(containerId);
      inspectData = details;

      const envArray = details.config?.env ?? [];
      originalEnv = [...envArray];

      envRows = envArray.map((entry) => {
        const eqIndex = entry.indexOf("=");
        if (eqIndex === -1) {
          return { key: entry, value: "", original: true };
        }
        return {
          key: entry.substring(0, eqIndex),
          value: entry.substring(eqIndex + 1),
          original: true,
        };
      });
    } catch (err: any) {
      console.error("Failed to load container details:", err);
      error = typeof err === "string" ? err : err.message || "Failed to load container details";
      toast.error("Failed to load container details");
    } finally {
      isLoading = false;
    }
  }

  function addRow() {
    envRows = [...envRows, { key: "", value: "", original: false }];
  }

  // match by reference, not index, since the list shown may be filtered
  function removeRow(row: EnvRow) {
    envRows = envRows.filter((r) => r !== row);
  }

  // docker cant edit env on a live container, so we recreate it from scratch
  function requestApply() {
    if (validationErrors.length > 0) {
      toast.error(validationErrors[0]);
      return;
    }
    confirmDialogOpen = true;
  }

  async function applyChanges() {
    if (!inspectData) return;

    try {
      isApplying = true;
      error = null;
      confirmDialogOpen = false;

      const newEnv = envRows
        .filter((r) => r.key.trim())
        .map((r) => `${r.key}=${r.value}`);

      // carry over ports/volumes/etc from the old container so we dont lose them
      const portBindings: Record<string, Array<{ host_ip?: string; host_port: string }>> = {};
      if (inspectData.host_config?.port_bindings) {
        for (const [port, bindings] of Object.entries(inspectData.host_config.port_bindings)) {
          if (bindings) {
            portBindings[port] = bindings.map((b) => ({
              host_ip: b.host_ip || undefined,
              host_port: b.host_port,
            }));
          }
        }
      }

      const volumes: string[] = [];
      if (inspectData.host_config?.binds) {
        volumes.push(...inspectData.host_config.binds);
      }

      const config: CreateContainerConfig = {
        name: containerName.replace(/^\//, ""),
        image: inspectData.config.image,
        cmd: inspectData.config.cmd?.length ? inspectData.config.cmd : undefined,
        env: newEnv,
        ports: Object.keys(portBindings).length > 0 ? portBindings : undefined,
        volumes: volumes.length > 0 ? volumes : undefined,
        restart_policy: inspectData.host_config?.restart_policy?.name || undefined,
        memory_limit: inspectData.host_config?.memory || undefined,
        cpu_shares: inspectData.host_config?.cpu_shares || undefined,
        network_mode: inspectData.host_config?.network_mode || undefined,
      };

      const wasRunning = inspectData.state?.running ?? false;

      // stop -> remove -> recreate -> start. order matters here
      if (wasRunning) {
        toast.info("Stopping container...");
        await stopContainer(containerId, 10);
      }

      toast.info("Removing old container...");
      await removeContainer(containerId, true, false);

      toast.info("Creating new container...");
      const newId = await createContainer(config);

      // only restart if it was running before, warna leave it stopped
      if (wasRunning) {
        toast.info("Starting new container...");
        await startContainer(newId);
      }

      toast.success("Container recreated with updated environment variables");

      await containersStore.loadContainers();
      onOpenChange(false);
    } catch (err: any) {
      console.error("Failed to apply env changes:", err);
      error = typeof err === "string" ? err : err.message || "Failed to recreate container";
      toast.error("Failed to apply changes: " + (typeof err === "string" ? err : err.message));
    } finally {
      isApplying = false;
    }
  }

  function resetChanges() {
    envRows = originalEnv.map((entry) => {
      const eqIndex = entry.indexOf("=");
      if (eqIndex === -1) {
        return { key: entry, value: "", original: true };
      }
      return {
        key: entry.substring(0, eqIndex),
        value: entry.substring(eqIndex + 1),
        original: true,
      };
    });
    toast.info("Changes reset");
  }

  $effect(() => {
    if (open && containerId) {
      loadData();
    }
  });
</script>

<Sheet.Root {open} {onOpenChange}>
  <Sheet.Content side="right" class="w-full sm:max-w-3xl flex flex-col">
    <Sheet.Header class="space-y-4 flex-shrink-0">
      <div class="flex items-center justify-between">
        <div class="space-y-1">
          <Sheet.Title class="flex items-center gap-2">
            <Variable class="h-5 w-5" />
            Environment Variables
          </Sheet.Title>
          <Sheet.Description>
            Edit env vars for <span class="font-mono font-medium"
              >{containerName}</span
            >
          </Sheet.Description>
        </div>

        <div class="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onclick={() => loadData()}
            disabled={isLoading || isApplying}
          >
            <RefreshCw
              class="mr-2 h-4 w-4 {isLoading ? 'animate-spin' : ''}"
            />
            Reload
          </Button>
        </div>
      </div>

      <Alert.Root variant="destructive">
        <AlertTriangle class="h-4 w-4" />
        <Alert.Title>Destructive Operation</Alert.Title>
        <Alert.Description>
          Applying changes will stop, remove, and recreate the container with
          the updated environment variables. Data in non-persistent volumes
          will be lost.
        </Alert.Description>
      </Alert.Root>

      <div class="flex items-center gap-3">
        <div class="relative flex-1">
          <Search
            class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground"
          />
          <Input
            placeholder="Search variables..."
            bind:value={searchTerm}
            class="pl-10"
          />
        </div>
        <Button variant="outline" size="sm" onclick={addRow}>
          <Plus class="mr-1 h-4 w-4" />
          Add
        </Button>
      </div>
    </Sheet.Header>

    {#if error}
      <Alert.Root variant="destructive" class="my-4 flex-shrink-0">
        <AlertTriangle class="h-4 w-4" />
        <Alert.Title>Error</Alert.Title>
        <Alert.Description>{error}</Alert.Description>
      </Alert.Root>
    {/if}

    {#if validationErrors.length > 0}
      <Alert.Root variant="destructive" class="my-2 flex-shrink-0">
        <AlertTriangle class="h-4 w-4" />
        <Alert.Description>
          {#each validationErrors as ve}
            <div>{ve}</div>
          {/each}
        </Alert.Description>
      </Alert.Root>
    {/if}

    <div class="flex-1 mt-4 min-h-0">
      {#if isLoading && !inspectData}
        <div class="space-y-3 p-4">
          {#each Array(8) as _}
            <div class="flex items-center gap-4">
              <Skeleton class="h-8 w-48 rounded" />
              <Skeleton class="h-8 flex-1 rounded" />
              <Skeleton class="h-8 w-8 rounded" />
            </div>
          {/each}
        </div>
      {:else}
        <ScrollArea class="h-full">
          <div class="p-1">
            <Table.Root>
              <Table.Header>
                <Table.Row>
                  <Table.Head class="w-[35%]">Key</Table.Head>
                  <Table.Head class="w-[55%]">Value</Table.Head>
                  <Table.Head class="w-[10%] text-right">
                    <span class="sr-only">Actions</span>
                  </Table.Head>
                </Table.Row>
              </Table.Header>
              <Table.Body>
                {#each filteredRows as row (row)}
                  <Table.Row class="group">
                    <Table.Cell class="py-1 align-top">
                      <Input
                        bind:value={row.key}
                        placeholder="KEY"
                        class="font-mono text-sm h-8"
                        disabled={isApplying}
                      />
                    </Table.Cell>
                    <Table.Cell class="py-1 align-top">
                      <Input
                        bind:value={row.value}
                        placeholder="value"
                        class="font-mono text-sm h-8"
                        disabled={isApplying}
                      />
                    </Table.Cell>
                    <Table.Cell class="py-1 text-right align-top">
                      <Button
                        variant="ghost"
                        size="icon"
                        class="h-8 w-8 text-destructive opacity-0 group-hover:opacity-100 transition-opacity"
                        onclick={() => removeRow(row)}
                        disabled={isApplying}
                        title="Remove"
                      >
                        <Trash2 class="h-3.5 w-3.5" />
                      </Button>
                    </Table.Cell>
                  </Table.Row>
                {/each}

                {#if filteredRows.length === 0}
                  <Table.Row>
                    <Table.Cell colspan={3} class="text-center py-8">
                      {#if searchTerm.trim()}
                        <Search
                          class="mx-auto mb-2 h-8 w-8 text-muted-foreground/50"
                        />
                        <p class="text-sm text-muted-foreground">
                          No variables match "{searchTerm}"
                        </p>
                        <Button
                          variant="link"
                          size="sm"
                          class="mt-1"
                          onclick={() => (searchTerm = "")}
                        >
                          Clear search
                        </Button>
                      {:else}
                        <Variable
                          class="mx-auto mb-2 h-8 w-8 text-muted-foreground/50"
                        />
                        <p class="text-sm text-muted-foreground">
                          No environment variables. Click "Add" to create one.
                        </p>
                      {/if}
                    </Table.Cell>
                  </Table.Row>
                {/if}
              </Table.Body>
            </Table.Root>

            <div class="mt-2 px-2">
              <Button
                variant="outline"
                size="sm"
                class="w-full border-dashed"
                onclick={addRow}
                disabled={isApplying}
              >
                <Plus class="mr-1 h-4 w-4" />
                Add Variable
              </Button>
            </div>
          </div>
        </ScrollArea>
      {/if}
    </div>

    <div
      class="flex items-center justify-between border-t pt-4 mt-4 flex-shrink-0"
    >
      <div class="flex items-center gap-2">
        <Badge variant="secondary">
          {envRows.filter((r) => r.key.trim()).length} variables
        </Badge>
        {#if hasChanges}
          <Badge variant="default">Modified</Badge>
        {/if}
      </div>

      <div class="flex items-center gap-2">
        <Button
          variant="outline"
          size="sm"
          onclick={resetChanges}
          disabled={!hasChanges || isApplying}
        >
          Reset
        </Button>
        <Button
          size="sm"
          onclick={requestApply}
          disabled={!hasChanges || isApplying || validationErrors.length > 0}
        >
          {#if isApplying}
            <Loader2 class="mr-2 h-4 w-4 animate-spin" />
            Applying...
          {:else}
            <Save class="mr-2 h-4 w-4" />
            Apply Changes
          {/if}
        </Button>
      </div>
    </div>
  </Sheet.Content>
</Sheet.Root>

<AlertDialog.Root bind:open={confirmDialogOpen}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>Recreate Container?</AlertDialog.Title>
      <AlertDialog.Description>
        This will stop and remove the current container, then create a new
        one with the updated environment variables. The container name, image,
        ports, volumes, and other settings will be preserved.
        <br /><br />
        <strong>Data in non-persistent volumes will be lost.</strong>
        Make sure you have backups of any important data.
      </AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>Cancel</AlertDialog.Cancel>
      <AlertDialog.Action onclick={applyChanges}>
        Yes, Recreate Container
      </AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
