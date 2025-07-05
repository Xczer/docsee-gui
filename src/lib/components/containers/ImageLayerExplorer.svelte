<script lang="ts">
import { Badge } from "$lib/components/ui/badge";
import * as Sheet from "$lib/components/ui/sheet";
import { Separator } from "$lib/components/ui/separator";
import { Layers, Clock, HardDrive, RefreshCw, ChevronRight } from "lucide-svelte";
import { onMount } from "svelte";
import { toast } from "svelte-sonner";
import { getImageHistory, type ImageLayer } from "$lib/services/tauri-commands";

interface Props {
  imageId: string;
  imageName: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

let { imageId, imageName, open, onOpenChange }: Props = $props();

let layers = $state<ImageLayer[]>([]);
let isLoading = $state(false);

const totalSize = $derived(layers.reduce((sum, l) => sum + l.size, 0));

function formatSize(bytes: number) {
  if (bytes === 0) return "0 B";
  const k = 1024;
  const sizes = ["B", "KB", "MB", "GB"];
  const i = Math.floor(Math.log(Math.abs(bytes)) / Math.log(k));
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(1))} ${sizes[i]}`;
}

function formatCreatedBy(cmd: string) {
  // make the raw docker cmd look like the dockerfile line it came from
  if (cmd.startsWith("/bin/sh -c #(nop)")) {
    return cmd.replace("/bin/sh -c #(nop)", "").trim();
  }
  if (cmd.startsWith("/bin/sh -c ")) {
    return "RUN " + cmd.replace("/bin/sh -c ", "");
  }
  return cmd;
}

function getLayerType(cmd: string) {
  if (cmd.includes("COPY") || cmd.includes("ADD")) return "copy";
  if (cmd.includes("RUN")) return "run";
  if (cmd.includes("ENV")) return "env";
  if (cmd.includes("EXPOSE")) return "expose";
  if (cmd.includes("CMD") || cmd.includes("ENTRYPOINT")) return "cmd";
  if (cmd.includes("WORKDIR")) return "workdir";
  if (cmd.includes("LABEL")) return "label";
  return "other";
}

function getLayerColor(type: string) {
  switch (type) {
    case "copy": return "bg-blue-500/10 text-blue-600 border-blue-500/20";
    case "run": return "bg-green-500/10 text-green-600 border-green-500/20";
    case "env": return "bg-purple-500/10 text-purple-600 border-purple-500/20";
    case "expose": return "bg-yellow-500/10 text-yellow-600 border-yellow-500/20";
    case "cmd": return "bg-red-500/10 text-red-600 border-red-500/20";
    case "workdir": return "bg-cyan-500/10 text-cyan-600 border-cyan-500/20";
    default: return "bg-muted text-muted-foreground";
  }
}

function getSizePercentage(size: number) {
  if (totalSize === 0) return 0;
  return Math.max((size / totalSize) * 100, 0.5);
}

async function loadHistory() {
  try {
    isLoading = true;
    layers = await getImageHistory(imageId);
  } catch (error: any) {
    console.error("Failed to load image history:", error);
    toast.error("Failed to load image layers");
  } finally {
    isLoading = false;
  }
}

$effect(() => {
  if (open && imageId) {
    loadHistory();
  }
});
</script>

<Sheet.Root bind:open onOpenChange={onOpenChange}>
  <Sheet.Content side="right" class="w-full sm:max-w-xl overflow-y-auto">
    <Sheet.Header>
      <Sheet.Title class="flex items-center gap-2">
        <Layers class="h-5 w-5" />
        Image Layers
      </Sheet.Title>
      <Sheet.Description>
        {imageName}
      </Sheet.Description>
    </Sheet.Header>

    <div class="mt-6 space-y-6">
      {#if isLoading}
        <div class="flex items-center justify-center py-12">
          <RefreshCw class="h-6 w-6 animate-spin mr-2" />
          <span>Loading layers...</span>
        </div>
      {:else}
        <!-- Summary -->
        <div class="flex items-center gap-4 p-4 bg-muted/50 rounded-lg">
          <div class="text-center">
            <div class="text-2xl font-bold">{layers.length}</div>
            <div class="text-xs text-muted-foreground">Layers</div>
          </div>
          <Separator orientation="vertical" class="h-10" />
          <div class="text-center">
            <div class="text-2xl font-bold">{formatSize(totalSize)}</div>
            <div class="text-xs text-muted-foreground">Total Size</div>
          </div>
        </div>

        <!-- Size Bar Visualization -->
        <div class="space-y-2">
          <h4 class="text-sm font-medium">Size Distribution</h4>
          <div class="flex h-6 rounded-lg overflow-hidden border">
            {#each layers as layer, i}
              {#if layer.size > 0}
                <div
                  class="h-full transition-all hover:opacity-80"
                  style="width: {getSizePercentage(layer.size)}%; background-color: hsl({(i * 37) % 360}, 60%, 50%);"
                  title="Layer {i + 1}: {formatSize(layer.size)}"
                ></div>
              {/if}
            {/each}
          </div>
        </div>

        <!-- Layer List -->
        <div class="space-y-2">
          <h4 class="text-sm font-medium">Layer Details</h4>
          {#each layers as layer, i}
            {@const displayCmd = formatCreatedBy(layer.created_by)}
            {@const layerType = getLayerType(displayCmd)}
            <div class="p-3 border rounded-lg space-y-2 hover:bg-muted/30 transition-colors">
              <div class="flex items-start justify-between gap-2">
                <div class="flex items-center gap-2 min-w-0">
                  <span class="text-xs text-muted-foreground font-mono shrink-0">#{layers.length - i}</span>
                  <Badge variant="outline" class="{getLayerColor(layerType)} text-xs">
                    {layerType.toUpperCase()}
                  </Badge>
                </div>
                <div class="flex items-center gap-2 shrink-0">
                  {#if layer.size > 0}
                    <Badge variant="secondary" class="text-xs font-mono">
                      <HardDrive class="h-3 w-3 mr-1" />
                      {formatSize(layer.size)}
                    </Badge>
                  {:else}
                    <Badge variant="outline" class="text-xs font-mono">0 B</Badge>
                  {/if}
                </div>
              </div>
              <div class="text-xs font-mono text-muted-foreground break-all line-clamp-3" title={displayCmd}>
                {displayCmd}
              </div>
              {#if layer.size > 0}
                <div class="w-full bg-muted rounded-full h-1.5">
                  <div
                    class="h-1.5 rounded-full transition-all"
                    style="width: {getSizePercentage(layer.size)}%; background-color: hsl({(i * 37) % 360}, 60%, 50%);"
                  ></div>
                </div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </Sheet.Content>
</Sheet.Root>
