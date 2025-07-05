<script lang="ts">
  import { Hammer, Plus, Trash2, RefreshCw } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { Separator } from "$lib/components/ui/separator";
  import { buildImage } from "$lib/services/tauri-commands";
  import { imagesStore } from "$lib/stores/images.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  let contextPath = $state("");
  let dockerfile = $state("Dockerfile");
  let imageTag = $state("");
  let buildArgs = $state<{ key: string; value: string }[]>([]);
  let newArgKey = $state("");
  let newArgValue = $state("");
  let isBuilding = $state(false);
  let buildOutput = $state<string[]>([]);
  let buildError = $state<string | null>(null);

  const canBuild = $derived(contextPath.trim().length > 0 && imageTag.trim().length > 0 && !isBuilding);

  function addBuildArg() {
    if (newArgKey.trim()) {
      buildArgs = [...buildArgs, { key: newArgKey.trim(), value: newArgValue.trim() }];
      newArgKey = "";
      newArgValue = "";
    }
  }

  function removeBuildArg(index: number) {
    buildArgs = buildArgs.filter((_, i) => i !== index);
  }

  async function handleBuild() {
    if (!canBuild) return;

    try {
      isBuilding = true;
      buildError = null;
      buildOutput = [];

      const argsMap: Record<string, string> = {};
      for (const arg of buildArgs) {
        argsMap[arg.key] = arg.value;
      }

      const output = await buildImage(
        contextPath.trim(),
        dockerfile.trim() || "Dockerfile",
        imageTag.trim(),
        argsMap,
      );

      buildOutput = output;
      toast.success(`Successfully built image ${imageTag.trim()}`);
      await imagesStore.loadImages(true);
    } catch (err: any) {
      console.error("Build failed:", err);
      buildError = err.message || err || "Build failed";
      toast.error("Image build failed");
    } finally {
      isBuilding = false;
    }
  }

  function resetForm() {
    contextPath = "";
    dockerfile = "Dockerfile";
    imageTag = "";
    buildArgs = [];
    buildOutput = [];
    buildError = null;
  }
</script>

<Dialog.Root {open} {onOpenChange}>
  <Dialog.Content class="sm:max-w-2xl">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Hammer class="h-5 w-5" />
        Build Image
      </Dialog.Title>
      <Dialog.Description>
        Build a Docker image from a Dockerfile
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <!-- Context Path -->
      <div class="space-y-2">
        <Label for="context">Build Context Path</Label>
        <Input
          id="context"
          placeholder="/path/to/project"
          bind:value={contextPath}
          disabled={isBuilding}
        />
        <p class="text-xs text-muted-foreground">
          Absolute path to the build context directory
        </p>
      </div>

      <!-- Dockerfile -->
      <div class="space-y-2">
        <Label for="dockerfile">Dockerfile</Label>
        <Input
          id="dockerfile"
          placeholder="Dockerfile"
          bind:value={dockerfile}
          disabled={isBuilding}
        />
      </div>

      <!-- Image Tag -->
      <div class="space-y-2">
        <Label for="tag">Image Tag</Label>
        <Input
          id="tag"
          placeholder="myapp:latest"
          bind:value={imageTag}
          disabled={isBuilding}
        />
      </div>

      <!-- Build Arguments -->
      <div class="space-y-2">
        <Label>Build Arguments</Label>
        {#if buildArgs.length > 0}
          <div class="space-y-2">
            {#each buildArgs as arg, index}
              <div class="flex items-center gap-2">
                <Badge variant="outline" class="font-mono text-xs">
                  {arg.key}={arg.value}
                </Badge>
                <Button
                  variant="ghost"
                  size="icon"
                  class="h-6 w-6"
                  onclick={() => removeBuildArg(index)}
                  disabled={isBuilding}
                >
                  <Trash2 class="h-3 w-3" />
                </Button>
              </div>
            {/each}
          </div>
        {/if}
        <div class="flex items-center gap-2">
          <Input
            placeholder="ARG_NAME"
            bind:value={newArgKey}
            class="flex-1"
            disabled={isBuilding}
          />
          <Input
            placeholder="value"
            bind:value={newArgValue}
            class="flex-1"
            disabled={isBuilding}
          />
          <Button
            variant="outline"
            size="sm"
            onclick={addBuildArg}
            disabled={!newArgKey.trim() || isBuilding}
          >
            <Plus class="h-4 w-4" />
          </Button>
        </div>
      </div>

      <!-- Build Output -->
      {#if buildOutput.length > 0 || buildError}
        <Separator />
        <div class="space-y-2">
          <Label>Build Output</Label>
          {#if buildError}
            <div class="text-sm text-destructive">{buildError}</div>
          {/if}
          {#if buildOutput.length > 0}
            <ScrollArea class="h-48 rounded-md border">
              <pre class="p-3 text-xs font-mono">{buildOutput.join("\n")}</pre>
            </ScrollArea>
          {/if}
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => onOpenChange(false)} disabled={isBuilding}>
        Cancel
      </Button>
      <Button onclick={handleBuild} disabled={!canBuild}>
        {#if isBuilding}
          <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          Building...
        {:else}
          <Hammer class="mr-2 h-4 w-4" />
          Build
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
