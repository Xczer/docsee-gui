<script lang="ts">
import {
  Info,
  Copy,
  Download,
  RefreshCw,
  AlertCircle,
  FileText,
} from "lucide-svelte";

import { Button } from "$lib/components/ui/button";
import { Badge } from "$lib/components/ui/badge";
import * as Sheet from "$lib/components/ui/sheet";
import * as Alert from "$lib/components/ui/alert";
import { Skeleton } from "$lib/components/ui/skeleton";
import { ScrollArea } from "$lib/components/ui/scroll-area";

import { describeK8sResource } from "$lib/services/k8s-commands";
import { toast } from "svelte-sonner";

interface Props {
  namespace: string;
  resourceType: string;
  resourceName: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

const { namespace, resourceType, resourceName, open, onOpenChange }: Props = $props();

let output = $state("");
let isLoading = $state(false);
let error = $state<string | null>(null);

$effect(() => {
  if (open && resourceName) {
    loadDescription();
  }
});

async function loadDescription() {
  isLoading = true;
  error = null;
  try {
    output = await describeK8sResource(namespace, resourceType, resourceName);
  } catch (e: any) {
    error = typeof e === "string" ? e : e?.message || "Failed to describe resource";
    output = "";
  } finally {
    isLoading = false;
  }
}

function handleCopy() {
  if (output) {
    navigator.clipboard.writeText(output);
    toast.success("Description copied to clipboard");
  }
}

function handleDownload() {
  if (!output) return;
  const blob = new Blob([output], { type: "text/plain" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `${resourceType}-${resourceName}-describe.txt`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
  toast.success("Description downloaded");
}
</script>

<Sheet.Root {open} onOpenChange={onOpenChange}>
  <Sheet.Content class="sm:max-w-[700px] flex flex-col">
    <Sheet.Header>
      <Sheet.Title class="flex items-center gap-2">
        <Info class="h-5 w-5" />
        Describe: {resourceName}
      </Sheet.Title>
      <Sheet.Description>
        <Badge variant="outline" class="mr-1">{resourceType}</Badge>
        in namespace
        <Badge variant="outline" class="ml-1">{namespace}</Badge>
      </Sheet.Description>
    </Sheet.Header>

    <!-- Controls -->
    <div class="flex items-center gap-2 px-1 py-2 border-b">
      <div class="ml-auto flex items-center gap-1">
        <Button variant="ghost" size="icon" class="h-8 w-8" onclick={handleCopy} title="Copy">
          <Copy class="h-4 w-4" />
        </Button>
        <Button variant="ghost" size="icon" class="h-8 w-8" onclick={handleDownload} title="Download">
          <Download class="h-4 w-4" />
        </Button>
        <Button
          variant="ghost"
          size="icon"
          class="h-8 w-8"
          onclick={loadDescription}
          disabled={isLoading}
          title="Refresh"
        >
          <RefreshCw class="h-4 w-4 {isLoading ? 'animate-spin' : ''}" />
        </Button>
      </div>
    </div>

    <!-- Content -->
    <div class="flex-1 min-h-0">
      {#if error}
        <Alert.Root variant="destructive" class="m-4">
          <AlertCircle class="h-4 w-4" />
          <Alert.Title>Error</Alert.Title>
          <Alert.Description>{error}</Alert.Description>
        </Alert.Root>
      {:else if isLoading && !output}
        <div class="p-4 space-y-2">
          {#each Array(12) as _}
            <Skeleton class="h-4 w-full" />
          {/each}
        </div>
      {:else if !output}
        <div class="flex flex-col items-center justify-center h-full text-center p-4">
          <FileText class="mb-4 h-10 w-10 text-muted-foreground/50" />
          <p class="text-sm text-muted-foreground">No description available.</p>
        </div>
      {:else}
        <ScrollArea class="h-full">
          <pre class="p-4 text-xs font-mono whitespace-pre-wrap break-all leading-relaxed text-foreground/90">{output}</pre>
        </ScrollArea>
      {/if}
    </div>
  </Sheet.Content>
</Sheet.Root>
