<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Switch } from "$lib/components/ui/switch";
  import * as Card from "$lib/components/ui/card";
  import * as Select from "$lib/components/ui/select";
  import { Badge } from "$lib/components/ui/badge";
  import { Gpu, Plus, Trash2, Monitor } from "lucide-svelte";

  export interface DeviceRequest {
    driver: string;
    count: number;
    device_ids: string[];
    capabilities: string[][];
    options: Record<string, string>;
  }

  interface Props {
    devices: string[];
    deviceRequests: DeviceRequest[];
    onchange: (devices: string[], deviceRequests: DeviceRequest[]) => void;
  }

  const { devices: initialDevices = [], deviceRequests: initialRequests = [], onchange }: Props = $props();

  let devices = $state<string[]>([...initialDevices]);
  let deviceRequests = $state<DeviceRequest[]>([...initialRequests]);
  let newDevicePath = $state("");
  let gpuEnabled = $state(false);
  let gpuCount = $state<string>("all");

  // pull gpu toggle state back out of whatever was already configured
  $effect(() => {
    const hasGpu = initialRequests.some((r) =>
      r.capabilities?.some((cap) => cap.includes("gpu"))
    );
    if (hasGpu) {
      gpuEnabled = true;
      const gpuReq = initialRequests.find((r) =>
        r.capabilities?.some((cap) => cap.includes("gpu"))
      );
      if (gpuReq) {
        gpuCount = gpuReq.count === -1 ? "all" : String(gpuReq.count);
      }
    }
  });

  function emitChange() {
    onchange([...devices], [...deviceRequests]);
  }

  function addDevice() {
    const path = newDevicePath.trim();
    if (!path) return;
    if (devices.includes(path)) return;
    devices = [...devices, path];
    newDevicePath = "";
    emitChange();
  }

  function removeDevice(index: number) {
    devices = devices.filter((_, i) => i !== index);
    emitChange();
  }

  function handleGpuToggle(enabled: boolean) {
    gpuEnabled = enabled;
    updateGpuRequest();
  }

  function handleGpuCountChange(count: string) {
    gpuCount = count;
    updateGpuRequest();
  }

  function updateGpuRequest() {
    // drop old gpu entries first, then re-add if still enabled
    let filtered = deviceRequests.filter(
      (r) => !r.capabilities?.some((cap) => cap.includes("gpu"))
    );

    if (gpuEnabled) {
      const countNum = gpuCount === "all" ? -1 : parseInt(gpuCount, 10);
      const gpuRequest: DeviceRequest = {
        driver: "nvidia",
        count: countNum,
        device_ids: [],
        capabilities: [["gpu"]],
        options: {},
      };
      filtered = [...filtered, gpuRequest];
    }

    deviceRequests = filtered;
    emitChange();
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      addDevice();
    }
  }
</script>

<Card.Root>
  <Card.Header>
    <Card.Title class="flex items-center gap-2">
      <Monitor class="h-5 w-5" />
      Devices & GPU
    </Card.Title>
    <Card.Description>
      Configure device passthrough and GPU access for the container
    </Card.Description>
  </Card.Header>
  <Card.Content class="space-y-5">
    <!-- GPU Passthrough -->
    <div class="space-y-3">
      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label class="text-sm font-medium">GPU Passthrough</Label>
          <p class="text-xs text-muted-foreground">
            Enable NVIDIA GPU access inside the container
          </p>
        </div>
        <Switch
          checked={gpuEnabled}
          onCheckedChange={handleGpuToggle}
        />
      </div>

      {#if gpuEnabled}
        <div class="ml-1 space-y-3 rounded-md border p-3 bg-muted/30">
          <div class="space-y-2">
            <Label>GPU Count</Label>
            <Select.Root type="single" value={gpuCount} onValueChange={handleGpuCountChange}>
              <Select.Trigger class="w-full">
                <span>{gpuCount === "all" ? "All GPUs" : `${gpuCount} GPU${parseInt(gpuCount) !== 1 ? "s" : ""}`}</span>
              </Select.Trigger>
              <Select.Content>
                <Select.Item value="all">All GPUs</Select.Item>
                <Select.Item value="1">1 GPU</Select.Item>
                <Select.Item value="2">2 GPUs</Select.Item>
                <Select.Item value="4">4 GPUs</Select.Item>
              </Select.Content>
            </Select.Root>
          </div>

          <div class="rounded-md border border-blue-200 bg-blue-50 dark:border-blue-900 dark:bg-blue-950/30 p-2.5">
            <p class="text-xs text-blue-800 dark:text-blue-200">
              Requires NVIDIA Container Toolkit to be installed on the host.
              Equivalent to <code class="text-xs font-mono bg-blue-100 dark:bg-blue-900 px-1 rounded">--gpus {gpuCount === "all" ? "all" : gpuCount}</code> in docker run.
            </p>
          </div>

          <div class="text-xs text-muted-foreground space-y-1">
            <p class="font-medium">Device request preview:</p>
            <pre class="rounded bg-muted p-2 font-mono text-xs overflow-x-auto">{JSON.stringify(
              {
                driver: "nvidia",
                count: gpuCount === "all" ? -1 : parseInt(gpuCount),
                capabilities: [["gpu"]],
              },
              null,
              2
            )}</pre>
          </div>
        </div>
      {/if}
    </div>

    <!-- Device Paths -->
    <div class="space-y-3">
      <div class="flex items-center justify-between">
        <div class="space-y-0.5">
          <Label class="text-sm font-medium">Device Mappings</Label>
          <p class="text-xs text-muted-foreground">
            Map host devices into the container
          </p>
        </div>
        <Badge variant="secondary">{devices.length}</Badge>
      </div>

      <div class="flex items-center gap-2">
        <Input
          placeholder="/dev/nvidia0, /dev/snd, /dev/video0..."
          bind:value={newDevicePath}
          onkeydown={handleKeyDown}
          class="font-mono text-sm flex-1"
        />
        <Button
          variant="outline"
          size="sm"
          onclick={addDevice}
          disabled={!newDevicePath.trim()}
        >
          <Plus class="mr-1 h-3 w-3" />
          Add
        </Button>
      </div>

      {#if devices.length > 0}
        <div class="space-y-1.5">
          {#each devices as device, i}
            <div class="flex items-center justify-between rounded-md border px-3 py-2 bg-muted/30">
              <div class="flex items-center gap-2">
                <Monitor class="h-4 w-4 text-muted-foreground shrink-0" />
                <span class="font-mono text-sm">{device}</span>
              </div>
              <Button
                variant="ghost"
                size="icon"
                class="h-7 w-7 shrink-0"
                onclick={() => removeDevice(i)}
              >
                <Trash2 class="h-3.5 w-3.5 text-destructive" />
              </Button>
            </div>
          {/each}
        </div>
      {:else}
        <p class="text-sm text-muted-foreground">No device mappings configured</p>
      {/if}

      <p class="text-xs text-muted-foreground">
        Device paths are mapped as <code class="text-xs font-mono bg-muted px-1 rounded">host_path:container_path</code> with full access.
        Common devices: <code class="text-xs font-mono bg-muted px-1 rounded">/dev/nvidia0</code>,
        <code class="text-xs font-mono bg-muted px-1 rounded">/dev/snd</code>,
        <code class="text-xs font-mono bg-muted px-1 rounded">/dev/video0</code>,
        <code class="text-xs font-mono bg-muted px-1 rounded">/dev/dri</code>
      </p>
    </div>
  </Card.Content>
</Card.Root>
