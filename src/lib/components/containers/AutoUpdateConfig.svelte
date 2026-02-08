<script lang="ts">
  import {
    RefreshCw,
    Download,
    Clock,
    CheckCircle2,
    AlertCircle,
    ArrowUpCircle,
    Settings,
    Info,
  } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Card from "$lib/components/ui/card";
  import * as Alert from "$lib/components/ui/alert";
  import * as Select from "$lib/components/ui/select";
  import { Switch } from "$lib/components/ui/switch";
  import { Label } from "$lib/components/ui/label";
  import { Separator } from "$lib/components/ui/separator";
  import { autoUpdateStore } from "$lib/stores/auto-update.svelte";
  import type { ImageUpdateStatus, AutoUpdateResult } from "$lib/stores/auto-update.svelte";
  import { containersStore } from "$lib/stores/containers.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    containerId: string;
    containerName: string;
    imageRef: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { containerId, containerName, imageRef, open, onOpenChange }: Props = $props();

  let updateResult = $state<AutoUpdateResult | null>(null);

  const config = $derived(autoUpdateStore.getConfig(containerId));
  const status = $derived(autoUpdateStore.getStatus(containerId));
  const isChecking = $derived(autoUpdateStore.isChecking(containerId));
  const isUpdating = $derived(autoUpdateStore.isUpdating(containerId));
  const isEnabled = $derived(config?.enabled ?? false);
  const schedule = $derived(config?.schedule ?? "manual");

  const lastCheckedFormatted = $derived.by(() => {
    if (!config?.lastChecked) return "Never";
    return new Date(config.lastChecked).toLocaleString();
  });

  const scheduleOptions = [
    { value: "manual", label: "Manual only" },
    { value: "daily", label: "Daily" },
    { value: "weekly", label: "Weekly" },
  ];

  const selectedScheduleLabel = $derived(
    scheduleOptions.find((o) => o.value === schedule)?.label ?? "Manual only",
  );

  async function handleCheckForUpdate() {
    const result = await autoUpdateStore.checkForUpdate(containerId, imageRef);
    if (result) {
      if (result.update_available) {
        toast.info("Update available for " + containerName);
      } else {
        toast.success("Image is up to date");
      }
    } else if (autoUpdateStore.error) {
      toast.error(autoUpdateStore.error);
    }
  }

  async function handlePerformUpdate() {
    const result = await autoUpdateStore.performUpdate(containerId);
    if (result) {
      updateResult = result;
      if (result.success) {
        toast.success("Container updated successfully");
        await containersStore.loadContainers();
      } else {
        toast.error("Update failed: " + result.message);
      }
    } else if (autoUpdateStore.error) {
      toast.error(autoUpdateStore.error);
    }
  }

  function handleToggleAutoUpdate(checked: boolean) {
    autoUpdateStore.toggleAutoUpdate(containerId, checked);
  }

  function handleScheduleChange(value: string | undefined) {
    if (value) {
      autoUpdateStore.setSchedule(
        containerId,
        value as "manual" | "daily" | "weekly",
      );
    }
  }
</script>

<Sheet.Root {open} {onOpenChange}>
  <Sheet.Content side="right" class="w-full sm:max-w-lg flex flex-col">
    <Sheet.Header class="space-y-4 flex-shrink-0">
      <div class="space-y-1">
        <Sheet.Title class="flex items-center gap-2">
          <ArrowUpCircle class="h-5 w-5" />
          Auto-Update
        </Sheet.Title>
        <Sheet.Description>
          Configure automatic image updates for
          <span class="font-mono font-medium">{containerName}</span>
        </Sheet.Description>
      </div>
    </Sheet.Header>

    <div class="flex-1 space-y-6 overflow-y-auto py-4">
      <Card.Root>
        <Card.Header class="pb-3">
          <Card.Title class="text-sm flex items-center gap-2">
            <Info class="h-4 w-4" />
            Current Image
          </Card.Title>
        </Card.Header>
        <Card.Content class="space-y-2 text-sm">
          <div class="flex justify-between items-center">
            <span class="text-muted-foreground">Reference</span>
            <span class="font-mono text-xs truncate max-w-[250px]" title={imageRef}>
              {imageRef}
            </span>
          </div>
          {#if status}
            <div class="flex justify-between items-center">
              <span class="text-muted-foreground">Current Digest</span>
              <span
                class="font-mono text-xs truncate max-w-[200px]"
                title={status.current_digest}
              >
                {status.current_digest
                  ? status.current_digest.substring(0, 24) + "..."
                  : "Unknown"}
              </span>
            </div>
            {#if status.update_available}
              <div class="flex justify-between items-center">
                <span class="text-muted-foreground">Latest Digest</span>
                <span
                  class="font-mono text-xs truncate max-w-[200px]"
                  title={status.latest_digest}
                >
                  {status.latest_digest.substring(0, 24)}...
                </span>
              </div>
            {/if}
          {/if}
          <div class="flex justify-between items-center">
            <span class="text-muted-foreground">Last Checked</span>
            <span class="text-xs">{lastCheckedFormatted}</span>
          </div>
        </Card.Content>
      </Card.Root>

      {#if status?.update_available}
        <Alert.Root class="border-yellow-500/50 bg-yellow-500/10">
          <ArrowUpCircle class="h-4 w-4 text-yellow-500" />
          <Alert.Title class="text-yellow-500">Update Available</Alert.Title>
          <Alert.Description class="text-sm">
            A newer version of <span class="font-mono">{imageRef}</span> is available.
            Updating will stop the current container, pull the new image, and recreate
            the container with the same configuration.
          </Alert.Description>
          <div class="mt-3">
            <Button
              size="sm"
              onclick={handlePerformUpdate}
              disabled={isUpdating}
            >
              {#if isUpdating}
                <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
                Updating...
              {:else}
                <Download class="mr-2 h-4 w-4" />
                Update Now
              {/if}
            </Button>
          </div>
        </Alert.Root>
      {:else if status && !status.update_available}
        <Alert.Root class="border-green-500/50 bg-green-500/10">
          <CheckCircle2 class="h-4 w-4 text-green-500" />
          <Alert.Title class="text-green-500">Up to Date</Alert.Title>
          <Alert.Description class="text-sm">
            The container is running the latest version of the image.
          </Alert.Description>
        </Alert.Root>
      {/if}

      {#if updateResult}
        <Alert.Root
          variant={updateResult.success ? "default" : "destructive"}
          class={updateResult.success ? "border-green-500/50 bg-green-500/10" : ""}
        >
          {#if updateResult.success}
            <CheckCircle2 class="h-4 w-4 text-green-500" />
          {:else}
            <AlertCircle class="h-4 w-4" />
          {/if}
          <Alert.Title>{updateResult.success ? "Update Complete" : "Update Failed"}</Alert.Title>
          <Alert.Description class="text-sm space-y-1">
            <p>{updateResult.message}</p>
            {#if updateResult.success}
              <p class="font-mono text-xs mt-1">
                New container: {updateResult.new_container_id.substring(0, 12)}
              </p>
            {/if}
          </Alert.Description>
        </Alert.Root>
      {/if}

      <Separator />

      <div class="space-y-4">
        <Button
          variant="outline"
          class="w-full"
          onclick={handleCheckForUpdate}
          disabled={isChecking}
        >
          {#if isChecking}
            <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
            Checking...
          {:else}
            <RefreshCw class="mr-2 h-4 w-4" />
            Check for Updates
          {/if}
        </Button>
      </div>

      <Separator />

      <Card.Root>
        <Card.Header class="pb-3">
          <Card.Title class="text-sm flex items-center gap-2">
            <Settings class="h-4 w-4" />
            Auto-Update Settings
          </Card.Title>
        </Card.Header>
        <Card.Content class="space-y-4">
          <div class="flex items-center justify-between">
            <div class="space-y-0.5">
              <Label>Enable Auto-Update</Label>
              <p class="text-xs text-muted-foreground">
                Automatically check for newer image versions
              </p>
            </div>
            <Switch
              checked={isEnabled}
              onCheckedChange={handleToggleAutoUpdate}
            />
          </div>

          {#if isEnabled}
            <div class="space-y-2">
              <Label>Check Schedule</Label>
              <Select.Root
                type="single"
                value={schedule}
                onValueChange={handleScheduleChange}
              >
                <Select.Trigger class="w-full">
                  <Clock class="mr-2 h-4 w-4" />
                  {selectedScheduleLabel}
                </Select.Trigger>
                <Select.Content>
                  {#each scheduleOptions as option (option.value)}
                    <Select.Item value={option.value}>{option.label}</Select.Item>
                  {/each}
                </Select.Content>
              </Select.Root>
              <p class="text-xs text-muted-foreground">
                {#if schedule === "manual"}
                  Updates will only be checked when you click "Check for Updates".
                {:else if schedule === "daily"}
                  Checks for updates once every 24 hours automatically.
                {:else}
                  Checks for updates once every 7 days automatically.
                {/if}
              </p>
            </div>
          {/if}
        </Card.Content>
      </Card.Root>

      <div class="rounded-lg border border-muted p-3 text-xs text-muted-foreground space-y-1">
        <p class="font-medium">How auto-update works:</p>
        <ol class="list-decimal list-inside space-y-0.5 ml-1">
          <li>Pulls the latest version of the image from the registry</li>
          <li>Compares the digest with the current running image</li>
          <li>If different, stops the container and recreates it with the same config</li>
          <li>Starts the new container with the updated image</li>
        </ol>
        <p class="mt-2 text-yellow-600 dark:text-yellow-400">
          Note: The container will experience brief downtime during the update.
        </p>
      </div>
    </div>
  </Sheet.Content>
</Sheet.Root>
