<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import * as Select from "$lib/components/ui/select";
  import { updateContainerResources } from "$lib/services/tauri-commands";
  import type { ContainerInspect } from "$lib/types/container";
  import { Settings } from "lucide-svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    containerId: string;
    containerName: string;
    inspectData?: ContainerInspect | null;
  }

  const { open, onOpenChange, containerId, containerName, inspectData }: Props = $props();

  let memoryValue = $state("");
  let memoryUnit = $state<string>("mb");
  let cpuShares = $state("");
  let cpusetCpus = $state("");
  let restartPolicy = $state<string>("no");
  let maxRetries = $state("");
  let isUpdating = $state(false);

  const showMaxRetries = $derived(restartPolicy === "on-failure");

  // fill the form with whatever limits the container already has
  $effect(() => {
    if (open && inspectData) {
      const hc = inspectData.host_config;
      if (hc.memory && hc.memory > 0) {
        // show as GB only if it divides evenly, else fall back to MB
        if (hc.memory >= 1073741824 && hc.memory % 1073741824 === 0) {
          memoryValue = String(hc.memory / 1073741824);
          memoryUnit = "gb";
        } else {
          memoryValue = String(Math.round(hc.memory / 1048576));
          memoryUnit = "mb";
        }
      } else {
        memoryValue = "";
        memoryUnit = "mb";
      }
      cpuShares = hc.cpu_shares ? String(hc.cpu_shares) : "";
      cpusetCpus = hc.cpuset_cpus || "";
      if (hc.restart_policy) {
        restartPolicy = hc.restart_policy.name || "no";
        maxRetries = hc.restart_policy.maximum_retry_count
          ? String(hc.restart_policy.maximum_retry_count)
          : "";
      }
    }
  });

  function getMemoryBytes(): number | undefined {
    if (!memoryValue.trim()) return undefined;
    const val = Number.parseFloat(memoryValue);
    if (Number.isNaN(val) || val <= 0) return undefined;
    return memoryUnit === "gb" ? val * 1073741824 : val * 1048576;
  }

  async function handleUpdate() {
    try {
      isUpdating = true;
      const memLimit = getMemoryBytes();
      const cpuSh = cpuShares.trim() ? Number.parseInt(cpuShares, 10) : undefined;
      const cpuSet = cpusetCpus.trim() || undefined;
      const rPolicy = restartPolicy !== "no" ? restartPolicy : undefined;
      const rMaxRetries =
        restartPolicy === "on-failure" && maxRetries.trim()
          ? Number.parseInt(maxRetries, 10)
          : undefined;

      await updateContainerResources(
        containerId,
        memLimit,
        cpuSh,
        cpuSet,
        rPolicy,
        rMaxRetries,
      );
      toast.success(`Resource limits updated for ${containerName}`);
      onOpenChange(false);
    } catch (error: any) {
      console.error("Failed to update resource limits:", error);
      toast.error(`Failed to update resources: ${typeof error === "string" ? error : error.message}`);
    } finally {
      isUpdating = false;
    }
  }
</script>

<Dialog.Root {open} {onOpenChange}>
  <Dialog.Content class="max-w-md">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Settings class="h-5 w-5" />
        Resource Limits
      </Dialog.Title>
      <Dialog.Description>
        Configure resource limits for <strong>{containerName}</strong>
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4">
      <!-- Memory Limit -->
      <div class="space-y-2">
        <Label>Memory Limit</Label>
        <div class="flex gap-2">
          <Input
            placeholder="e.g. 512"
            bind:value={memoryValue}
            type="number"
            min="0"
            class="flex-1"
          />
          <Select.Root type="single" bind:value={memoryUnit}>
            <Select.Trigger class="w-[80px]">
              <span>{memoryUnit === "gb" ? "GB" : "MB"}</span>
            </Select.Trigger>
            <Select.Content>
              <Select.Item value="mb">MB</Select.Item>
              <Select.Item value="gb">GB</Select.Item>
            </Select.Content>
          </Select.Root>
        </div>
        <p class="text-xs text-muted-foreground">Leave empty for no limit</p>
      </div>

      <!-- CPU Shares -->
      <div class="space-y-2">
        <Label for="cpu-shares">CPU Shares</Label>
        <Input
          id="cpu-shares"
          placeholder="e.g. 1024 (default)"
          bind:value={cpuShares}
          type="number"
          min="0"
        />
        <p class="text-xs text-muted-foreground">Relative weight (default: 1024)</p>
      </div>

      <!-- CPU Set -->
      <div class="space-y-2">
        <Label for="cpuset-cpus">CPU Set</Label>
        <Input
          id="cpuset-cpus"
          placeholder="e.g. 0,1 or 0-3"
          bind:value={cpusetCpus}
        />
        <p class="text-xs text-muted-foreground">CPUs to use (e.g. 0,1 or 0-3)</p>
      </div>

      <!-- Restart Policy -->
      <div class="space-y-2">
        <Label>Restart Policy</Label>
        <Select.Root type="single" bind:value={restartPolicy}>
          <Select.Trigger class="w-full">
            <span class="truncate">{restartPolicy}</span>
          </Select.Trigger>
          <Select.Content>
            <Select.Item value="no">no</Select.Item>
            <Select.Item value="always">always</Select.Item>
            <Select.Item value="unless-stopped">unless-stopped</Select.Item>
            <Select.Item value="on-failure">on-failure</Select.Item>
          </Select.Content>
        </Select.Root>
      </div>

      <!-- Max Retries (shown for on-failure) -->
      {#if showMaxRetries}
        <div class="space-y-2">
          <Label for="max-retries">Max Retries</Label>
          <Input
            id="max-retries"
            placeholder="e.g. 5"
            bind:value={maxRetries}
            type="number"
            min="0"
          />
        </div>
      {/if}
    </div>

    <Dialog.Footer class="flex gap-2">
      <Button variant="outline" onclick={() => onOpenChange(false)}>
        Cancel
      </Button>
      <Button onclick={handleUpdate} disabled={isUpdating}>
        {#if isUpdating}
          Updating...
        {:else}
          <Settings class="mr-2 h-4 w-4" />
          Update
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
