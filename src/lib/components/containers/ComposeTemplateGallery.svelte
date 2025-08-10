<script lang="ts">
  import {
    Search,
    Copy,
    Eye,
    ArrowLeft,
    Globe,
    Shield,
    Database,
    BarChart3,
    Activity,
    Mail,
    HardDrive,
    GitBranch,
    Cloud,
    Network,
    LayoutGrid,
    BookTemplate,
  } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Card from "$lib/components/ui/card";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { Separator } from "$lib/components/ui/separator";
  import {
    composeTemplates,
    categoryLabels,
    categoryColors,
    type ComposeTemplate,
  } from "$lib/data/compose-templates";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    onDeploy?: (yaml: string, templateName: string) => void;
  }

  const { open, onOpenChange, onDeploy }: Props = $props();

  let searchTerm = $state("");
  let activeCategory = $state<string>("all");
  let selectedTemplate = $state<ComposeTemplate | null>(null);

  // backend sends icon name as string, map it to the actual component
  const iconMap: Record<string, typeof Globe> = {
    Globe,
    Shield,
    Database,
    BarChart3,
    Activity,
    Mail,
    HardDrive,
    GitBranch,
    Cloud,
    Network,
  };

  function getIcon(name: string) {
    return iconMap[name] || LayoutGrid;
  }

  const categories = $derived.by(() => {
    const cats = new Set<string>();
    for (const t of composeTemplates) {
      cats.add(t.category);
    }
    return Array.from(cats);
  });

  const filteredTemplates = $derived.by(() => {
    let templates = composeTemplates;

    if (activeCategory !== "all") {
      templates = templates.filter((t) => t.category === activeCategory);
    }

    if (searchTerm.trim()) {
      const term = searchTerm.toLowerCase();
      templates = templates.filter(
        (t) =>
          t.name.toLowerCase().includes(term) ||
          t.description.toLowerCase().includes(term) ||
          t.tags.some((tag) => tag.toLowerCase().includes(term)),
      );
    }

    return templates;
  });

  async function handleCopyYaml(template: ComposeTemplate) {
    try {
      await navigator.clipboard.writeText(template.yaml);
      toast.success(`Copied ${template.name} YAML to clipboard`);
    } catch {
      toast.error("Failed to copy to clipboard");
    }
  }

  function handleDeploy(template: ComposeTemplate) {
    if (onDeploy) {
      onDeploy(template.yaml, template.name);
      onOpenChange(false);
    } else {
      handleCopyYaml(template);
    }
  }

  function handleSelectTemplate(template: ComposeTemplate) {
    selectedTemplate = template;
  }

  function handleBackToGallery() {
    selectedTemplate = null;
  }
</script>

<Dialog.Root {open} {onOpenChange}>
  <Dialog.Content class="max-w-4xl max-h-[85vh] flex flex-col">
    {#if selectedTemplate}
      <Dialog.Header class="flex-shrink-0">
        <div class="flex items-center gap-2">
          <Button
            variant="ghost"
            size="icon"
            class="h-8 w-8"
            onclick={handleBackToGallery}
          >
            <ArrowLeft class="h-4 w-4" />
          </Button>
          <div class="flex-1">
            <Dialog.Title class="flex items-center gap-2">
              {@const TemplateIcon = getIcon(selectedTemplate.icon)}
              <TemplateIcon class="h-5 w-5" />
              {selectedTemplate.name}
            </Dialog.Title>
            <Dialog.Description>{selectedTemplate.description}</Dialog.Description>
          </div>
        </div>
      </Dialog.Header>

      <div class="flex-1 min-h-0 mt-4">
        <div class="flex items-center gap-2 mb-3">
          <Badge
            class={categoryColors[selectedTemplate.category] || ""}
            variant="outline"
          >
            {categoryLabels[selectedTemplate.category] || selectedTemplate.category}
          </Badge>
          {#each selectedTemplate.tags as tag (tag)}
            <Badge variant="secondary" class="text-xs">{tag}</Badge>
          {/each}
        </div>

        <ScrollArea class="h-[45vh]">
          <pre
            class="rounded-lg border bg-muted/50 p-4 text-sm font-mono whitespace-pre overflow-x-auto">{selectedTemplate.yaml}</pre>
        </ScrollArea>
      </div>

      <div class="flex justify-end gap-2 pt-4 flex-shrink-0 border-t mt-2">
        <Button variant="outline" onclick={() => handleCopyYaml(selectedTemplate!)}>
          <Copy class="mr-2 h-4 w-4" />
          Copy YAML
        </Button>
        <Button onclick={() => handleDeploy(selectedTemplate!)}>
          Deploy Template
        </Button>
      </div>
    {:else}
      <Dialog.Header class="flex-shrink-0">
        <Dialog.Title class="flex items-center gap-2">
          <BookTemplate class="h-5 w-5" />
          Compose Template Gallery
        </Dialog.Title>
        <Dialog.Description>
          Choose a pre-configured Docker Compose template to get started quickly.
        </Dialog.Description>
      </Dialog.Header>

      <div class="space-y-3 flex-shrink-0 mt-2">
        <div class="relative">
          <Search class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            placeholder="Search templates..."
            bind:value={searchTerm}
            class="pl-10"
          />
        </div>

        <div class="flex flex-wrap gap-1.5">
          <Button
            variant={activeCategory === "all" ? "default" : "outline"}
            size="sm"
            class="h-7 text-xs"
            onclick={() => (activeCategory = "all")}
          >
            All
            <Badge
              variant={activeCategory === "all" ? "secondary" : "outline"}
              class="ml-1 h-4 min-w-[1rem] text-[10px] px-1"
            >
              {composeTemplates.length}
            </Badge>
          </Button>
          {#each categories as cat (cat)}
            {@const count = composeTemplates.filter((t) => t.category === cat).length}
            <Button
              variant={activeCategory === cat ? "default" : "outline"}
              size="sm"
              class="h-7 text-xs"
              onclick={() => (activeCategory = cat)}
            >
              {categoryLabels[cat] || cat}
              <Badge
                variant={activeCategory === cat ? "secondary" : "outline"}
                class="ml-1 h-4 min-w-[1rem] text-[10px] px-1"
              >
                {count}
              </Badge>
            </Button>
          {/each}
        </div>
      </div>

      <Separator class="my-2" />

      <div class="flex-1 min-h-0">
        {#if filteredTemplates.length === 0}
          <div class="flex flex-col items-center justify-center h-48 text-center">
            <Search class="mb-4 h-10 w-10 text-muted-foreground/50" />
            <h3 class="text-lg font-semibold">No templates found</h3>
            <p class="text-sm text-muted-foreground mt-1">
              Try a different search term or category filter.
            </p>
            {#if searchTerm || activeCategory !== "all"}
              <Button
                variant="link"
                size="sm"
                class="mt-2"
                onclick={() => {
                  searchTerm = "";
                  activeCategory = "all";
                }}
              >
                Clear filters
              </Button>
            {/if}
          </div>
        {:else}
          <ScrollArea class="h-[45vh]">
            <div class="grid grid-cols-1 md:grid-cols-2 gap-3 pr-4">
              {#each filteredTemplates as template (template.id)}
                {@const TemplateIcon = getIcon(template.icon)}
                <Card.Root
                  class="cursor-pointer transition-colors hover:bg-muted/50 group"
                >
                  <button
                    class="w-full text-left"
                    onclick={() => handleSelectTemplate(template)}
                  >
                    <Card.Header class="pb-2">
                      <div class="flex items-start justify-between gap-2">
                        <div class="flex items-center gap-2 min-w-0">
                          <div
                            class="flex-shrink-0 w-8 h-8 rounded-lg border bg-muted/50 flex items-center justify-center"
                          >
                            <TemplateIcon class="h-4 w-4" />
                          </div>
                          <div class="min-w-0">
                            <Card.Title class="text-sm">{template.name}</Card.Title>
                          </div>
                        </div>
                        <Badge
                          class={`text-[10px] flex-shrink-0 ${categoryColors[template.category] || ""}`}
                          variant="outline"
                        >
                          {categoryLabels[template.category] || template.category}
                        </Badge>
                      </div>
                    </Card.Header>
                    <Card.Content class="pt-0">
                      <p class="text-xs text-muted-foreground line-clamp-2">
                        {template.description}
                      </p>
                      <div class="flex flex-wrap gap-1 mt-2">
                        {#each template.tags.slice(0, 3) as tag (tag)}
                          <Badge variant="secondary" class="text-[10px] h-4 px-1.5">
                            {tag}
                          </Badge>
                        {/each}
                        {#if template.tags.length > 3}
                          <Badge variant="secondary" class="text-[10px] h-4 px-1.5">
                            +{template.tags.length - 3}
                          </Badge>
                        {/if}
                      </div>
                    </Card.Content>
                  </button>
                  <Card.Footer class="pt-0 flex justify-end gap-1.5">
                    <Button
                      variant="ghost"
                      size="sm"
                      class="h-7 text-xs opacity-0 group-hover:opacity-100 transition-opacity"
                      onclick={(e: MouseEvent) => {
                        e.stopPropagation();
                        handleCopyYaml(template);
                      }}
                    >
                      <Copy class="mr-1 h-3 w-3" />
                      Copy
                    </Button>
                    <Button
                      variant="ghost"
                      size="sm"
                      class="h-7 text-xs opacity-0 group-hover:opacity-100 transition-opacity"
                      onclick={(e: MouseEvent) => {
                        e.stopPropagation();
                        handleSelectTemplate(template);
                      }}
                    >
                      <Eye class="mr-1 h-3 w-3" />
                      Preview
                    </Button>
                  </Card.Footer>
                </Card.Root>
              {/each}
            </div>
          </ScrollArea>
        {/if}
      </div>
    {/if}
  </Dialog.Content>
</Dialog.Root>
