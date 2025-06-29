<script lang="ts">
import { Button } from "$lib/components/ui/button";
import * as Dialog from "$lib/components/ui/dialog";
import { Input } from "$lib/components/ui/input";
import { Label } from "$lib/components/ui/label";
import * as Select from "$lib/components/ui/select";
import { Separator } from "$lib/components/ui/separator";
import { Badge } from "$lib/components/ui/badge";
import { Plus, Trash2, Container, X, RefreshCw, BookTemplate } from "lucide-svelte";
import { toast } from "svelte-sonner";
import {
  createContainer,
  type CreateContainerConfig,
  type PortBinding,
} from "$lib/services/tauri-commands";
import { containersStore } from "$lib/stores/containers.svelte";
import { ContainerTemplatesDialog } from "$lib/components/containers";
import type { ContainerTemplate } from "$lib/data/container-templates";

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

let { open, onOpenChange }: Props = $props();

let isCreating = $state(false);
let templatesDialogOpen = $state(false);
let containerName = $state("");
let imageName = $state("");
let command = $state("");
let restartPolicy = $state("no");
let networkMode = $state("bridge");
let memoryLimit = $state("");
let cpuShares = $state("");

// user can add as many of these as they want
let portMappings = $state<{ hostPort: string; containerPort: string; protocol: string }[]>([]);
let envVars = $state<{ key: string; value: string }[]>([]);
let volumeMounts = $state<{ hostPath: string; containerPath: string }[]>([]);

function addPort() {
  portMappings = [...portMappings, { hostPort: "", containerPort: "", protocol: "tcp" }];
}

function removePort(index: number) {
  portMappings = portMappings.filter((_, i) => i !== index);
}

function addEnv() {
  envVars = [...envVars, { key: "", value: "" }];
}

function removeEnv(index: number) {
  envVars = envVars.filter((_, i) => i !== index);
}

function addVolume() {
  volumeMounts = [...volumeMounts, { hostPath: "", containerPath: "" }];
}

function removeVolume(index: number) {
  volumeMounts = volumeMounts.filter((_, i) => i !== index);
}

function applyTemplate(template: ContainerTemplate) {
  imageName = `${template.image}:${template.tag}`;
  containerName = "";
  command = "";
  restartPolicy = template.restartPolicy;
  networkMode = template.networkMode;
  memoryLimit = "";
  cpuShares = "";
  portMappings = template.ports.map((p) => ({ ...p }));
  envVars = template.env.map((e) => ({ ...e }));
  volumeMounts = template.volumes.map((v) => ({ ...v }));
  toast.success(`Template "${template.name}" applied`);
}

function resetForm() {
  containerName = "";
  imageName = "";
  command = "";
  restartPolicy = "no";
  networkMode = "bridge";
  memoryLimit = "";
  cpuShares = "";
  portMappings = [];
  envVars = [];
  volumeMounts = [];
}

async function handleCreate() {
  if (!imageName.trim()) {
    toast.error("Image name is required");
    return;
  }

  isCreating = true;

  try {
    const ports: Record<string, PortBinding[]> = {};
    for (const pm of portMappings) {
      if (pm.containerPort && pm.hostPort) {
        const key = `${pm.containerPort}/${pm.protocol}`;
        ports[key] = [{ host_port: pm.hostPort }];
      }
    }

    const env = envVars
      .filter((e) => e.key.trim())
      .map((e) => `${e.key}=${e.value}`);

    const volumes = volumeMounts
      .filter((v) => v.hostPath.trim() && v.containerPath.trim())
      .map((v) => `${v.hostPath}:${v.containerPath}`);

    const config: CreateContainerConfig = {
      name: containerName.trim() || undefined,
      image: imageName.trim(),
      cmd: command.trim() ? command.split(" ") : undefined,
      env: env.length > 0 ? env : undefined,
      ports: Object.keys(ports).length > 0 ? ports : undefined,
      volumes: volumes.length > 0 ? volumes : undefined,
      restart_policy: restartPolicy !== "no" ? restartPolicy : undefined,
      memory_limit: memoryLimit ? parseInt(memoryLimit) * 1024 * 1024 : undefined,
      cpu_shares: cpuShares ? parseInt(cpuShares) : undefined,
      network_mode: networkMode !== "bridge" ? networkMode : undefined,
    };

    const containerId = await createContainer(config);
    toast.success(`Container created: ${containerId.substring(0, 12)}`);

    await containersStore.loadContainers(true);

    resetForm();
    onOpenChange(false);
  } catch (error: any) {
    console.error("Failed to create container:", error);
    toast.error(`Failed to create container: ${typeof error === "string" ? error : error.message}`);
  } finally {
    isCreating = false;
  }
}
</script>

<Dialog.Root bind:open onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-2xl max-h-[85vh] overflow-y-auto">
    <Dialog.Header>
      <div class="flex items-center justify-between">
        <Dialog.Title class="flex items-center gap-2">
          <Container class="h-5 w-5" />
          Create Container
        </Dialog.Title>
        <Button variant="outline" size="sm" onclick={() => (templatesDialogOpen = true)}>
          <BookTemplate class="mr-1.5 h-4 w-4" />
          From Template
        </Button>
      </div>
      <Dialog.Description>
        Configure and create a new Docker container
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-6 py-4">
      <div class="space-y-4">
        <h3 class="text-sm font-semibold text-muted-foreground uppercase tracking-wider">Basic</h3>
        <div class="grid grid-cols-2 gap-4">
          <div class="space-y-2">
            <Label for="image">Image *</Label>
            <Input id="image" placeholder="nginx:latest" bind:value={imageName} />
          </div>
          <div class="space-y-2">
            <Label for="name">Container Name</Label>
            <Input id="name" placeholder="my-container" bind:value={containerName} />
          </div>
        </div>
        <div class="space-y-2">
          <Label for="command">Command</Label>
          <Input id="command" placeholder="/bin/sh -c 'echo hello'" bind:value={command} />
        </div>
      </div>

      <Separator />

      <div class="space-y-3">
        <div class="flex items-center justify-between">
          <h3 class="text-sm font-semibold text-muted-foreground uppercase tracking-wider">Port Mappings</h3>
          <Button variant="outline" size="sm" onclick={addPort}>
            <Plus class="mr-1 h-3 w-3" /> Add Port
          </Button>
        </div>
        {#each portMappings as pm, i}
          <div class="flex items-center gap-2">
            <Input placeholder="Host port" bind:value={pm.hostPort} class="w-28" />
            <span class="text-muted-foreground">:</span>
            <Input placeholder="Container port" bind:value={pm.containerPort} class="w-28" />
            <Select.Root type="single" bind:value={pm.protocol}>
              <Select.Trigger class="w-24">
                <span>{pm.protocol}</span>
              </Select.Trigger>
              <Select.Content>
                <Select.Item value="tcp">TCP</Select.Item>
                <Select.Item value="udp">UDP</Select.Item>
              </Select.Content>
            </Select.Root>
            <Button variant="ghost" size="icon" class="h-8 w-8 shrink-0" onclick={() => removePort(i)}>
              <Trash2 class="h-4 w-4 text-destructive" />
            </Button>
          </div>
        {/each}
        {#if portMappings.length === 0}
          <p class="text-sm text-muted-foreground">No port mappings configured</p>
        {/if}
      </div>

      <Separator />

      <div class="space-y-3">
        <div class="flex items-center justify-between">
          <h3 class="text-sm font-semibold text-muted-foreground uppercase tracking-wider">Environment Variables</h3>
          <Button variant="outline" size="sm" onclick={addEnv}>
            <Plus class="mr-1 h-3 w-3" /> Add Variable
          </Button>
        </div>
        {#each envVars as env, i}
          <div class="flex items-center gap-2">
            <Input placeholder="KEY" bind:value={env.key} class="font-mono" />
            <span class="text-muted-foreground">=</span>
            <Input placeholder="value" bind:value={env.value} class="font-mono" />
            <Button variant="ghost" size="icon" class="h-8 w-8 shrink-0" onclick={() => removeEnv(i)}>
              <Trash2 class="h-4 w-4 text-destructive" />
            </Button>
          </div>
        {/each}
        {#if envVars.length === 0}
          <p class="text-sm text-muted-foreground">No environment variables configured</p>
        {/if}
      </div>

      <Separator />

      <div class="space-y-3">
        <div class="flex items-center justify-between">
          <h3 class="text-sm font-semibold text-muted-foreground uppercase tracking-wider">Volume Mounts</h3>
          <Button variant="outline" size="sm" onclick={addVolume}>
            <Plus class="mr-1 h-3 w-3" /> Add Volume
          </Button>
        </div>
        {#each volumeMounts as vol, i}
          <div class="flex items-center gap-2">
            <Input placeholder="Host path" bind:value={vol.hostPath} class="font-mono" />
            <span class="text-muted-foreground">:</span>
            <Input placeholder="Container path" bind:value={vol.containerPath} class="font-mono" />
            <Button variant="ghost" size="icon" class="h-8 w-8 shrink-0" onclick={() => removeVolume(i)}>
              <Trash2 class="h-4 w-4 text-destructive" />
            </Button>
          </div>
        {/each}
        {#if volumeMounts.length === 0}
          <p class="text-sm text-muted-foreground">No volume mounts configured</p>
        {/if}
      </div>

      <Separator />

      <div class="space-y-4">
        <h3 class="text-sm font-semibold text-muted-foreground uppercase tracking-wider">Advanced</h3>
        <div class="grid grid-cols-2 gap-4">
          <div class="space-y-2">
            <Label>Restart Policy</Label>
            <Select.Root type="single" bind:value={restartPolicy}>
              <Select.Trigger>
                <span>{restartPolicy === "no" ? "No" : restartPolicy === "always" ? "Always" : restartPolicy === "unless-stopped" ? "Unless Stopped" : "On Failure"}</span>
              </Select.Trigger>
              <Select.Content>
                <Select.Item value="no">No</Select.Item>
                <Select.Item value="always">Always</Select.Item>
                <Select.Item value="unless-stopped">Unless Stopped</Select.Item>
                <Select.Item value="on-failure">On Failure</Select.Item>
              </Select.Content>
            </Select.Root>
          </div>
          <div class="space-y-2">
            <Label>Network Mode</Label>
            <Select.Root type="single" bind:value={networkMode}>
              <Select.Trigger>
                <span>{networkMode}</span>
              </Select.Trigger>
              <Select.Content>
                <Select.Item value="bridge">Bridge</Select.Item>
                <Select.Item value="host">Host</Select.Item>
                <Select.Item value="none">None</Select.Item>
              </Select.Content>
            </Select.Root>
          </div>
          <div class="space-y-2">
            <Label for="memory">Memory Limit (MB)</Label>
            <Input id="memory" type="number" placeholder="512" bind:value={memoryLimit} />
          </div>
          <div class="space-y-2">
            <Label for="cpu">CPU Shares</Label>
            <Input id="cpu" type="number" placeholder="1024" bind:value={cpuShares} />
          </div>
        </div>
      </div>
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => onOpenChange(false)}>Cancel</Button>
      <Button onclick={handleCreate} disabled={isCreating || !imageName.trim()}>
        {#if isCreating}
          <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          Creating...
        {:else}
          <Plus class="mr-2 h-4 w-4" />
          Create Container
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>

<ContainerTemplatesDialog
  bind:open={templatesDialogOpen}
  onOpenChange={(v) => (templatesDialogOpen = v)}
  onSelectTemplate={applyTemplate}
/>
