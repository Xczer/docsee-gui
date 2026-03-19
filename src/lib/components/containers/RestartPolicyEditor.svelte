<!-- Dedicated Restart Policy Editor Dialog -->
<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Label } from "$lib/components/ui/label";
  import { Input } from "$lib/components/ui/input";
  import * as Select from "$lib/components/ui/select";
  import { updateRestartPolicy } from "$lib/services/tauri-commands";
  import { RotateCcw } from "lucide-svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    containerId: string;
    containerName: string;
    currentPolicy?: string;
    currentMaxRetries?: number;
  }

  const { open, onOpenChange, containerId, containerName, currentPolicy = "no", currentMaxRetries }: Props = $props();

  let policy = $state<string>(currentPolicy);
  let maxRetries = $state<string>(currentMaxRetries ? String(currentMaxRetries) : "3");
  let saving = $state(false);

  const showMaxRetries = $derived(policy === "on-failure");

  const policyDescriptions: Record<string, string> = {
    "no": "Never automatically restart the container.",
    "always": "Always restart the container regardless of exit status.",
    "on-failure": "Restart only when the container exits with a non-zero exit code.",
    "unless-stopped": "Always restart unless the container was manually stopped.",
  };

  $effect(() => {
    if (open) {
      policy = currentPolicy || "no";
      maxRetries = currentMaxRetries ? String(currentMaxRetries) : "3";
    }
  });

  async function save() {
    saving = true;
    try {
      const retries = showMaxRetries && maxRetries ? parseInt(maxRetries) : undefined;
      await updateRestartPolicy(containerId, policy, retries);
      toast.success(`Restart policy updated to "${policy}"`);
      onOpenChange(false);
    } catch (e: any) {
      toast.error(`Failed to update restart policy: ${e}`);
    } finally {
      saving = false;
    }
  }
</script>

<Dialog.Root {open} onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-md">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <RotateCcw class="h-5 w-5" />
        Restart Policy — {containerName}
      </Dialog.Title>
      <Dialog.Description>
        Configure when Docker should automatically restart this container.
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-2">
      <div class="space-y-2">
        <Label>Policy</Label>
        <Select.Root type="single" bind:value={policy}>
          <Select.Trigger class="w-full">
            {policy || "Select policy"}
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="no">no — Never restart</Select.Item>
            <Select.Item value="always">always — Always restart</Select.Item>
            <Select.Item value="on-failure">on-failure — Restart on error</Select.Item>
            <Select.Item value="unless-stopped">unless-stopped — Restart unless stopped</Select.Item>
          </Select.Content>
        </Select.Root>
        {#if policy}
          <p class="text-sm text-muted-foreground">{policyDescriptions[policy] ?? ""}</p>
        {/if}
      </div>

      {#if showMaxRetries}
        <div class="space-y-2">
          <Label>Max Retries</Label>
          <Input
            type="number"
            min="1"
            max="100"
            bind:value={maxRetries}
            placeholder="e.g. 3"
          />
          <p class="text-sm text-muted-foreground">Maximum number of restart attempts before giving up.</p>
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => onOpenChange(false)}>Cancel</Button>
      <Button onclick={save} disabled={saving}>
        {saving ? "Saving..." : "Save Policy"}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
