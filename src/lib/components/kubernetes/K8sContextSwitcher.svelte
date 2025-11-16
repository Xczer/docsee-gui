<script lang="ts">
import {
  Server,
  Check,
  RefreshCw,
} from "lucide-svelte";

import { Button } from "$lib/components/ui/button";
import { Badge } from "$lib/components/ui/badge";
import * as DropdownMenu from "$lib/components/ui/dropdown-menu";

import type { K8sContext } from "$lib/types/kubernetes";
import { toast } from "svelte-sonner";

interface Props {
  contexts: K8sContext[];
  onSwitch: (name: string) => Promise<boolean>;
  isLoading?: boolean;
}

const { contexts, onSwitch, isLoading = false }: Props = $props();

let switching = $state(false);

const currentContext = $derived(contexts.find((c) => c.is_current));

async function handleSwitch(name: string) {
  if (switching) return;
  switching = true;
  try {
    const success = await onSwitch(name);
    if (success) {
      toast.success(`Switched to context: ${name}`);
    }
  } catch (e: any) {
    toast.error(`Failed to switch context: ${typeof e === "string" ? e : e?.message || "Unknown error"}`);
  } finally {
    switching = false;
  }
}
</script>

<DropdownMenu.Root>
  <DropdownMenu.Trigger>
    <Button variant="outline" size="sm" disabled={switching || isLoading} class="gap-2">
      {#if switching}
        <RefreshCw class="h-4 w-4 animate-spin" />
      {:else}
        <Server class="h-4 w-4" />
      {/if}
      <span class="truncate max-w-[160px]">
        {currentContext?.name || "No context"}
      </span>
    </Button>
  </DropdownMenu.Trigger>
  <DropdownMenu.Content align="end" class="w-[280px]">
    <DropdownMenu.Label>Kubernetes Contexts</DropdownMenu.Label>
    <DropdownMenu.Separator />
    {#if contexts.length === 0}
      <div class="py-4 text-center text-sm text-muted-foreground">
        No contexts available
      </div>
    {:else}
      {#each contexts as ctx (ctx.name)}
        <DropdownMenu.Item
          class="flex items-start gap-2 py-2"
          onclick={() => {
            if (!ctx.is_current) handleSwitch(ctx.name);
          }}
        >
          <div class="w-4 pt-0.5 flex-shrink-0">
            {#if ctx.is_current}
              <Check class="h-4 w-4 text-green-600" />
            {/if}
          </div>
          <div class="min-w-0 flex-1">
            <div class="font-medium text-sm truncate">{ctx.name}</div>
            <div class="text-xs text-muted-foreground truncate">
              Cluster: {ctx.cluster}
            </div>
            {#if ctx.namespace}
              <div class="text-xs text-muted-foreground">
                NS: {ctx.namespace}
              </div>
            {/if}
          </div>
          {#if ctx.is_current}
            <Badge variant="secondary" class="text-xs flex-shrink-0">current</Badge>
          {/if}
        </DropdownMenu.Item>
      {/each}
    {/if}
  </DropdownMenu.Content>
</DropdownMenu.Root>
