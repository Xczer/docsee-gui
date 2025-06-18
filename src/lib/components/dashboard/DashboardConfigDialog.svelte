<script lang="ts">
import * as Dialog from "$lib/components/ui/dialog";
import { Button } from "$lib/components/ui/button";
import { Switch } from "$lib/components/ui/switch";
import { Badge } from "$lib/components/ui/badge";
import {
  ArrowUp,
  ArrowDown,
  RotateCcw,
  GripVertical,
  LayoutDashboard,
} from "lucide-svelte";
import { dashboardStore } from "$lib/stores/dashboard.svelte";

interface Props {
  open: boolean;
  onOpenChange: (value: boolean) => void;
}

let { open = $bindable(), onOpenChange }: Props = $props();

const widgets = $derived(dashboardStore.widgets);
const sortedWidgets = $derived(
  widgets.slice().sort((a, b) => a.position - b.position)
);

function handleToggle(id: string) {
  dashboardStore.toggleWidget(id);
}

function handleMoveUp(id: string) {
  dashboardStore.moveUp(id);
}

function handleMoveDown(id: string) {
  dashboardStore.moveDown(id);
}

function handleReset() {
  dashboardStore.resetToDefaults();
}

function getSizeLabel(size: string) {
  switch (size) {
    case "small": return "1 col";
    case "medium": return "2 cols";
    case "large": return "Full";
    default: return size;
  }
}

function cycleSize(id: string) {
  const widget = widgets.find((w) => w.id === id);
  if (!widget) return;
  const sizes: Array<"small" | "medium" | "large"> = ["small", "medium", "large"];
  const currentIdx = sizes.indexOf(widget.size);
  const nextSize = sizes[(currentIdx + 1) % sizes.length];
  dashboardStore.resizeWidget(id, nextSize);
}
</script>

<Dialog.Root bind:open {onOpenChange}>
  <Dialog.Content class="max-w-lg">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <LayoutDashboard class="h-5 w-5" />
        Configure Dashboard Widgets
      </Dialog.Title>
      <Dialog.Description>
        Show, hide, and reorder your dashboard widgets.
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-2 max-h-[400px] overflow-y-auto py-2">
      {#each sortedWidgets as widget, idx (widget.id)}
        <div
          class="flex items-center gap-3 rounded-lg border p-3 transition-colors
            {widget.visible ? 'bg-background' : 'bg-muted/30 opacity-60'}"
        >
          <!-- Grip handle (visual only) -->
          <GripVertical class="h-4 w-4 text-muted-foreground shrink-0" />

          <!-- Widget info -->
          <div class="flex-1 min-w-0">
            <div class="flex items-center gap-2">
              <span class="text-sm font-medium">{widget.title}</span>
              <button
                type="button"
                onclick={() => cycleSize(widget.id)}
                class="cursor-pointer"
              >
                <Badge variant="outline" class="text-xs cursor-pointer hover:bg-muted">
                  {getSizeLabel(widget.size)}
                </Badge>
              </button>
            </div>
            <span class="text-xs text-muted-foreground">{widget.type}</span>
          </div>

          <!-- Controls -->
          <div class="flex items-center gap-1 shrink-0">
            <Button
              variant="ghost"
              size="sm"
              class="h-7 w-7 p-0"
              onclick={() => handleMoveUp(widget.id)}
              disabled={idx === 0}
            >
              <ArrowUp class="h-3 w-3" />
            </Button>
            <Button
              variant="ghost"
              size="sm"
              class="h-7 w-7 p-0"
              onclick={() => handleMoveDown(widget.id)}
              disabled={idx === sortedWidgets.length - 1}
            >
              <ArrowDown class="h-3 w-3" />
            </Button>
            <Switch
              checked={widget.visible}
              onCheckedChange={() => handleToggle(widget.id)}
            />
          </div>
        </div>
      {/each}
    </div>

    <Dialog.Footer class="flex items-center justify-between">
      <Button variant="outline" size="sm" onclick={handleReset}>
        <RotateCcw class="mr-2 h-4 w-4" />
        Reset to Defaults
      </Button>
      <Button onclick={() => onOpenChange(false)}>
        Done
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
