<script lang="ts">
  import {
    Rocket,
    RefreshCw,
    FolderOpen,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import * as Alert from "$lib/components/ui/alert";

  import { swarmStore } from "$lib/stores/swarm.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  let stackName = $state("");
  let composePath = $state("");
  let isDeploying = $state(false);
  let deployError = $state<string | null>(null);
  let deployOutput = $state<string | null>(null);

  const canDeploy = $derived(
    stackName.trim().length > 0 && composePath.trim().length > 0 && !isDeploying
  );

  async function handleDeploy() {
    if (!canDeploy) return;

    try {
      isDeploying = true;
      deployError = null;
      deployOutput = null;

      const result = await swarmStore.deployStack(composePath.trim(), stackName.trim());
      deployOutput = result;
      toast.success(`Stack "${stackName.trim()}" deployed successfully`);

      resetForm();
      onOpenChange(false);
    } catch (err: any) {
      console.error("Failed to deploy stack:", err);
      deployError = typeof err === "string" ? err : err?.message || "Failed to deploy stack";
      toast.error(`Failed to deploy stack: ${deployError}`);
    } finally {
      isDeploying = false;
    }
  }

  function resetForm() {
    stackName = "";
    composePath = "";
    deployError = null;
    deployOutput = null;
  }
</script>

<Dialog.Root {open} onOpenChange={(value) => { if (!value) resetForm(); onOpenChange(value); }}>
  <Dialog.Content class="sm:max-w-[500px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Rocket class="h-5 w-5" />
        Deploy Stack
      </Dialog.Title>
      <Dialog.Description>
        Deploy a new stack from a Docker Compose file
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <div class="space-y-2">
        <Label for="stack-name">Stack Name</Label>
        <Input
          id="stack-name"
          placeholder="my-stack"
          bind:value={stackName}
        />
      </div>

      <div class="space-y-2">
        <Label for="compose-path">Compose File Path</Label>
        <div class="flex gap-2">
          <Input
            id="compose-path"
            placeholder="/path/to/docker-compose.yml"
            bind:value={composePath}
            class="flex-1"
          />
        </div>
        <p class="text-xs text-muted-foreground">
          Absolute path to the Docker Compose file on the host
        </p>
      </div>

      {#if deployError}
        <Alert.Root variant="destructive">
          <Alert.Title>Deploy Failed</Alert.Title>
          <Alert.Description>{deployError}</Alert.Description>
        </Alert.Root>
      {/if}

      {#if deployOutput}
        <div class="space-y-1">
          <Label>Output</Label>
          <pre class="text-xs bg-muted p-3 rounded-md overflow-auto max-h-40 whitespace-pre-wrap">{deployOutput}</pre>
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => { resetForm(); onOpenChange(false); }}>
        Cancel
      </Button>
      <Button onclick={handleDeploy} disabled={!canDeploy}>
        {#if isDeploying}
          <RefreshCw class="h-4 w-4 mr-2 animate-spin" />
          Deploying...
        {:else}
          <Rocket class="h-4 w-4 mr-2" />
          Deploy Stack
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
