<script lang="ts">
  import { Plus, Trash2 } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    projectName: string;
    onConfirm: (envVars: Record<string, string>) => void;
  }

  let { open, onOpenChange, projectName, onConfirm }: Props = $props();

  let envRows = $state<{ key: string; value: string }[]>([]);

  function addRow() {
    envRows = [...envRows, { key: "", value: "" }];
  }

  function removeRow(index: number) {
    envRows = envRows.filter((_, i) => i !== index);
  }

  function handleStart() {
    const envVars: Record<string, string> = {};
    for (const row of envRows) {
      const trimmedKey = row.key.trim();
      if (trimmedKey) {
        envVars[trimmedKey] = row.value;
      }
    }
    onConfirm(envVars);
    envRows = [];
  }

  function handleCancel() {
    envRows = [];
    onOpenChange(false);
  }
</script>

<Dialog.Root {open} {onOpenChange}>
  <Dialog.Content class="sm:max-w-[540px]">
    <Dialog.Header>
      <Dialog.Title>Compose Up - Environment Variables</Dialog.Title>
      <Dialog.Description>
        {#if projectName}
          Override environment variables for <span class="font-semibold">{projectName}</span>.
        {:else}
          Configure environment variable overrides for your compose project.
        {/if}
        These will be passed to <code class="rounded bg-muted px-1 py-0.5 text-xs">docker compose up</code>.
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      {#if envRows.length === 0}
        <div class="flex flex-col items-center justify-center rounded-lg border border-dashed p-6 text-center">
          <p class="mb-2 text-sm text-muted-foreground">
            No environment variable overrides configured.
          </p>
          <p class="text-xs text-muted-foreground">
            Click "Add Variable" to override compose environment variables, or click "Start" to run without overrides.
          </p>
        </div>
      {:else}
        <div class="space-y-3">
          <div class="grid grid-cols-[1fr_1fr_auto] gap-2">
            <Label class="text-xs text-muted-foreground">Key</Label>
            <Label class="text-xs text-muted-foreground">Value</Label>
            <div class="w-8"></div>
          </div>
          {#each envRows as row, index}
            <div class="grid grid-cols-[1fr_1fr_auto] items-center gap-2">
              <Input
                placeholder="VARIABLE_NAME"
                bind:value={row.key}
                class="font-mono text-sm"
              />
              <Input
                placeholder="value"
                bind:value={row.value}
                class="font-mono text-sm"
              />
              <Button
                variant="ghost"
                size="icon"
                class="h-8 w-8 text-destructive hover:text-destructive"
                onclick={() => removeRow(index)}
              >
                <Trash2 class="h-4 w-4" />
              </Button>
            </div>
          {/each}
        </div>
      {/if}

      <Button variant="outline" size="sm" onclick={addRow} class="w-full">
        <Plus class="mr-2 h-4 w-4" />
        Add Variable
      </Button>
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={handleCancel}>Cancel</Button>
      <Button onclick={handleStart}>Start</Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
