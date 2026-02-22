<script lang="ts">
  import * as Dialog from "$lib/components/ui/dialog";
  import { Keyboard } from "lucide-svelte";
  import { Separator } from "$lib/components/ui/separator";

  let {
    open = $bindable(false),
    onOpenChange = (_open: boolean) => {},
  }: {
    open: boolean;
    onOpenChange?: (open: boolean) => void;
  } = $props();

  function handleOpenChange(value: boolean) {
    open = value;
    onOpenChange(value);
  }

  type Shortcut = {
    keys: string[];
    description: string;
  };

  type ShortcutCategory = {
    name: string;
    shortcuts: Shortcut[];
  };

  const isMac = typeof navigator !== "undefined" && navigator.platform?.includes("Mac");
  const modKey = isMac ? "\u2318" : "Ctrl";

  const categories: ShortcutCategory[] = [
    {
      name: "General",
      shortcuts: [
        { keys: ["?"], description: "Open keyboard shortcuts help" },
        { keys: [modKey, "K"], description: "Open command palette" },
        { keys: ["Escape"], description: "Close dialog / cancel action" },
        { keys: [modKey, "B"], description: "Toggle sidebar" },
      ],
    },
    {
      name: "Navigation",
      shortcuts: [
        { keys: ["G", "then", "D"], description: "Go to Dashboard" },
        { keys: ["G", "then", "C"], description: "Go to Containers" },
        { keys: ["G", "then", "I"], description: "Go to Images" },
        { keys: ["G", "then", "V"], description: "Go to Volumes" },
        { keys: ["G", "then", "N"], description: "Go to Networks" },
        { keys: ["G", "then", "S"], description: "Go to Settings" },
      ],
    },
    {
      name: "Container Actions",
      shortcuts: [
        { keys: ["R"], description: "Refresh current view" },
        { keys: ["/"], description: "Focus search / filter" },
      ],
    },
  ];
</script>

<Dialog.Root bind:open onOpenChange={handleOpenChange}>
  <Dialog.Content class="sm:max-w-lg max-h-[85vh] overflow-y-auto">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Keyboard class="h-5 w-5" />
        Keyboard Shortcuts
      </Dialog.Title>
      <Dialog.Description>
        Available keyboard shortcuts for navigating and managing DocSee.
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-6 py-4">
      {#each categories as category, i}
        {#if i > 0}
          <Separator />
        {/if}
        <div>
          <h3 class="text-sm font-semibold text-muted-foreground uppercase tracking-wider mb-3">
            {category.name}
          </h3>
          <div class="space-y-2">
            {#each category.shortcuts as shortcut}
              <div class="flex items-center justify-between py-1.5">
                <span class="text-sm text-foreground">{shortcut.description}</span>
                <div class="flex items-center gap-1 shrink-0 ml-4">
                  {#each shortcut.keys as key}
                    {#if key === "then"}
                      <span class="text-xs text-muted-foreground mx-0.5">then</span>
                    {:else}
                      <kbd
                        class="inline-flex h-6 min-w-6 items-center justify-center rounded border border-border bg-muted px-1.5 text-xs font-medium text-muted-foreground shadow-sm"
                      >
                        {key}
                      </kbd>
                    {/if}
                  {/each}
                </div>
              </div>
            {/each}
          </div>
        </div>
      {/each}
    </div>

    <Dialog.Footer>
      <p class="text-xs text-muted-foreground w-full text-center">
        Press <kbd class="inline-flex h-5 min-w-5 items-center justify-center rounded border border-border bg-muted px-1 text-[10px] font-medium text-muted-foreground">?</kbd> to toggle this dialog
      </p>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
