<script lang="ts">
import * as Dialog from "$lib/components/ui/dialog";
import { Button } from "$lib/components/ui/button";
import { Input } from "$lib/components/ui/input";
import { Badge } from "$lib/components/ui/badge";
import * as Card from "$lib/components/ui/card";
import { Search, Package, Tag } from "lucide-svelte";
import {
  containerTemplates,
  templateCategories,
  type ContainerTemplate,
} from "$lib/data/container-templates";

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onSelectTemplate: (template: ContainerTemplate) => void;
}

let { open = $bindable(), onOpenChange, onSelectTemplate }: Props = $props();

let searchQuery = $state("");
let selectedCategory = $state<string | null>(null);

let filteredTemplates = $derived.by(() => {
  let results = containerTemplates;

  if (selectedCategory) {
    results = results.filter((t) => t.category === selectedCategory);
  }

  if (searchQuery.trim()) {
    const query = searchQuery.toLowerCase();
    results = results.filter(
      (t) =>
        t.name.toLowerCase().includes(query) ||
        t.description.toLowerCase().includes(query) ||
        t.image.toLowerCase().includes(query) ||
        t.category.toLowerCase().includes(query),
    );
  }

  return results;
});

function handleSelect(template: ContainerTemplate) {
  onSelectTemplate(template);
  onOpenChange(false);
}

function handleCategoryClick(category: string) {
  if (selectedCategory === category) {
    selectedCategory = null;
  } else {
    selectedCategory = category;
  }
}
</script>

<Dialog.Root bind:open {onOpenChange}>
  <Dialog.Content class="max-w-4xl max-h-[85vh] overflow-y-auto">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Package class="h-5 w-5" />
        Container Templates
      </Dialog.Title>
      <Dialog.Description>
        Choose a template to quickly configure a new container
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <!-- Search -->
      <div class="relative">
        <Search
          class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground"
        />
        <Input
          placeholder="Search templates..."
          bind:value={searchQuery}
          class="pl-9"
        />
      </div>

      <!-- Category filters -->
      <div class="flex flex-wrap gap-2">
        {#each templateCategories as category}
          <button
            class="inline-flex items-center rounded-full border px-2.5 py-0.5 text-xs font-semibold transition-colors cursor-pointer {selectedCategory ===
            category
              ? 'bg-primary text-primary-foreground border-primary'
              : 'bg-background text-foreground border-border hover:bg-accent'}"
            onclick={() => handleCategoryClick(category)}
          >
            {category}
          </button>
        {/each}
        {#if selectedCategory}
          <button
            class="inline-flex items-center rounded-full border border-border px-2.5 py-0.5 text-xs font-semibold text-muted-foreground hover:bg-accent transition-colors cursor-pointer"
            onclick={() => (selectedCategory = null)}
          >
            Clear filter
          </button>
        {/if}
      </div>

      <!-- Template grid -->
      {#if filteredTemplates.length === 0}
        <div class="text-center py-8 text-muted-foreground">
          No templates match your search
        </div>
      {:else}
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
          {#each filteredTemplates as template}
            <Card.Root
              class="flex flex-col hover:border-primary/50 transition-colors"
            >
              <Card.Header class="pb-2">
                <div class="flex items-start justify-between gap-2">
                  <Card.Title class="text-sm font-semibold">
                    {template.name}
                  </Card.Title>
                  <Badge variant="secondary" class="text-[10px] shrink-0">
                    {template.category}
                  </Badge>
                </div>
                <Card.Description class="text-xs">
                  {template.description}
                </Card.Description>
              </Card.Header>
              <Card.Content class="pb-3 pt-0 flex-1">
                <div
                  class="flex items-center gap-1.5 text-xs text-muted-foreground"
                >
                  <Tag class="h-3 w-3" />
                  <span class="font-mono"
                    >{template.image}:{template.tag}</span
                  >
                </div>
              </Card.Content>
              <Card.Footer class="pt-0">
                <Button
                  variant="outline"
                  size="sm"
                  class="w-full"
                  onclick={() => handleSelect(template)}
                >
                  Use Template
                </Button>
              </Card.Footer>
            </Card.Root>
          {/each}
        </div>
      {/if}
    </div>
  </Dialog.Content>
</Dialog.Root>
