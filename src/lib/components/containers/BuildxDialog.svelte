<!-- Docker Buildx Multi-Platform Build Dialog -->
<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Label } from "$lib/components/ui/label";
  import { Input } from "$lib/components/ui/input";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { buildxBuild } from "$lib/services/tauri-commands";
  import { Layers, AlertCircle } from "lucide-svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { open, onOpenChange }: Props = $props();

  let contextPath = $state("");
  let dockerfile = $state("Dockerfile");
  let tag = $state("");
  let push = $state(false);
  let building = $state(false);
  let output = $state<string[]>([]);
  let error = $state("");

  const PLATFORM_OPTIONS = [
    { value: "linux/amd64", label: "linux/amd64 (x86_64)" },
    { value: "linux/arm64", label: "linux/arm64 (Apple M1/M2, AWS Graviton)" },
    { value: "linux/arm/v7", label: "linux/arm/v7 (Raspberry Pi)" },
    { value: "linux/arm/v6", label: "linux/arm/v6 (Raspberry Pi Zero)" },
    { value: "linux/386", label: "linux/386 (32-bit x86)" },
    { value: "linux/ppc64le", label: "linux/ppc64le (IBM Power)" },
    { value: "linux/s390x", label: "linux/s390x (IBM Z)" },
  ];

  let selectedPlatforms = $state<string[]>(["linux/amd64", "linux/arm64"]);

  function togglePlatform(value: string) {
    if (selectedPlatforms.includes(value)) {
      selectedPlatforms = selectedPlatforms.filter(p => p !== value);
    } else {
      selectedPlatforms = [...selectedPlatforms, value];
    }
  }

  async function startBuild() {
    if (!contextPath || !tag || selectedPlatforms.length === 0) {
      error = "Context path, tag, and at least one platform are required.";
      return;
    }
    building = true;
    output = [];
    error = "";
    try {
      const result = await buildxBuild(contextPath, dockerfile, tag, selectedPlatforms, {}, push);
      output = result.lines;
      toast.success(`Multi-platform build complete: ${tag}`);
    } catch (e: any) {
      error = String(e);
      toast.error("Build failed");
    } finally {
      building = false;
    }
  }

  $effect(() => {
    if (!open) {
      output = [];
      error = "";
      building = false;
    }
  });
</script>

<Dialog.Root {open} onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-2xl max-h-[85vh] flex flex-col">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Layers class="h-5 w-5" />
        Docker Buildx — Multi-Platform Build
      </Dialog.Title>
      <Dialog.Description>
        Build container images for multiple CPU architectures simultaneously using Docker Buildx.
      </Dialog.Description>
    </Dialog.Header>

    <div class="flex-1 overflow-y-auto space-y-4 py-2">
      <div class="grid grid-cols-2 gap-4">
        <div class="space-y-2">
          <Label>Build Context Path *</Label>
          <Input bind:value={contextPath} placeholder="/path/to/project" />
        </div>
        <div class="space-y-2">
          <Label>Dockerfile</Label>
          <Input bind:value={dockerfile} placeholder="Dockerfile" />
        </div>
      </div>

      <div class="space-y-2">
        <Label>Image Tag *</Label>
        <Input bind:value={tag} placeholder="myorg/myimage:latest" />
      </div>

      <div class="space-y-2">
        <Label>Target Platforms *</Label>
        <div class="grid grid-cols-2 gap-2">
          {#each PLATFORM_OPTIONS as platform}
            <label class="flex items-center gap-2 p-2 border rounded-md cursor-pointer hover:bg-muted/50">
              <Checkbox
                checked={selectedPlatforms.includes(platform.value)}
                onCheckedChange={() => togglePlatform(platform.value)}
              />
              <span class="text-sm">{platform.label}</span>
            </label>
          {/each}
        </div>
      </div>

      <div class="flex items-center gap-2">
        <Checkbox bind:checked={push} />
        <Label class="cursor-pointer">Push to registry after build</Label>
        <span class="text-xs text-muted-foreground">(requires `docker login`)</span>
      </div>

      {#if error}
        <div class="flex items-start gap-2 p-3 rounded-md bg-destructive/10 text-destructive text-sm">
          <AlertCircle class="h-4 w-4 mt-0.5 flex-shrink-0" />
          <span>{error}</span>
        </div>
      {/if}

      {#if output.length > 0}
        <div class="space-y-1">
          <Label>Build Output</Label>
          <div class="bg-black text-green-400 font-mono text-xs p-3 rounded-md max-h-48 overflow-y-auto">
            {#each output as line}
              <div>{line}</div>
            {/each}
          </div>
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => onOpenChange(false)}>Close</Button>
      <Button onclick={startBuild} disabled={building || selectedPlatforms.length === 0}>
        {#if building}
          Building...
        {:else}
          <Layers class="h-4 w-4 mr-2" />
          Build
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
