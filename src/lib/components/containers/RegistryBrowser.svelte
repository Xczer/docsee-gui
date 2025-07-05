<script lang="ts">
  import {
    Search, Star, Shield, Download, RefreshCw, Package,
    AlertCircle, HardDrive, Calendar, Tag, ChevronLeft
  } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import * as Card from "$lib/components/ui/card";
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Table from "$lib/components/ui/table";
  import * as Alert from "$lib/components/ui/alert";
  import { Skeleton } from "$lib/components/ui/skeleton";
  import {
    searchRegistry,
    getRegistryTags,
    pullImage,
    type RegistrySearchResult,
    type RegistryTag,
  } from "$lib/services/tauri-commands";
  import { imagesStore } from "$lib/stores/images.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { open, onOpenChange }: Props = $props();

  let searchQuery = $state("");
  let searchResults = $state<RegistrySearchResult[]>([]);
  let isSearching = $state(false);
  let searchError = $state<string | null>(null);

  let selectedImage = $state<RegistrySearchResult | null>(null);
  let tags = $state<RegistryTag[]>([]);
  let isLoadingTags = $state(false);
  let tagsError = $state<string | null>(null);
  let pullingTag = $state<string | null>(null);

  async function handleSearch() {
    if (!searchQuery.trim()) return;

    isSearching = true;
    searchError = null;
    selectedImage = null;
    tags = [];

    try {
      searchResults = await searchRegistry(searchQuery.trim(), 25);
    } catch (err: any) {
      searchError = typeof err === "string" ? err : err.message || "Search failed";
      searchResults = [];
    } finally {
      isSearching = false;
    }
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      handleSearch();
    }
  }

  async function handleSelectImage(result: RegistrySearchResult) {
    selectedImage = result;
    isLoadingTags = true;
    tagsError = null;

    try {
      tags = await getRegistryTags(result.name, 1, 25);
    } catch (err: any) {
      tagsError = typeof err === "string" ? err : err.message || "Failed to load tags";
      tags = [];
    } finally {
      isLoadingTags = false;
    }
  }

  async function handlePullTag(tagName: string) {
    if (!selectedImage) return;

    pullingTag = tagName;
    try {
      await pullImage(selectedImage.name, tagName);
      toast.success(`Pulled ${selectedImage.name}:${tagName}`);
      await imagesStore.loadImages(true);
    } catch (err: any) {
      toast.error(`Pull failed: ${typeof err === "string" ? err : err.message}`);
    } finally {
      pullingTag = null;
    }
  }

  function formatSize(bytes: number | null): string {
    if (!bytes) return "N/A";
    const units = ["B", "KB", "MB", "GB"];
    let size = bytes;
    let unitIndex = 0;
    while (size >= 1024 && unitIndex < units.length - 1) {
      size /= 1024;
      unitIndex++;
    }
    return `${size.toFixed(1)} ${units[unitIndex]}`;
  }

  function formatDate(dateStr: string | null): string {
    if (!dateStr) return "N/A";
    return new Date(dateStr).toLocaleDateString();
  }

  function handleBack() {
    selectedImage = null;
    tags = [];
    tagsError = null;
  }
</script>

<Sheet.Root {open} {onOpenChange}>
  <Sheet.Content class="sm:max-w-[700px] overflow-y-auto">
    <Sheet.Header>
      <Sheet.Title class="flex items-center gap-2">
        <Package class="h-5 w-5" />
        Registry Browser
      </Sheet.Title>
      <Sheet.Description>
        Search Docker Hub and browse image tags
      </Sheet.Description>
    </Sheet.Header>

    <div class="space-y-4 py-4">
      <!-- Search Bar -->
      <div class="flex items-center gap-2">
        {#if selectedImage}
          <Button variant="ghost" size="icon" class="shrink-0" onclick={handleBack}>
            <ChevronLeft class="h-4 w-4" />
          </Button>
        {/if}
        <div class="relative flex-1">
          <Search class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            placeholder="Search Docker Hub..."
            bind:value={searchQuery}
            onkeydown={handleKeyDown}
            class="pl-10"
          />
        </div>
        <Button onclick={handleSearch} disabled={isSearching || !searchQuery.trim()}>
          {#if isSearching}
            <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
          {:else}
            <Search class="mr-2 h-4 w-4" />
          {/if}
          Search
        </Button>
      </div>

      {#if searchError}
        <Alert.Root variant="destructive">
          <AlertCircle class="h-4 w-4" />
          <Alert.Title>Search Error</Alert.Title>
          <Alert.Description>{searchError}</Alert.Description>
        </Alert.Root>
      {/if}

      {#if tagsError}
        <Alert.Root variant="destructive">
          <AlertCircle class="h-4 w-4" />
          <Alert.Title>Error Loading Tags</Alert.Title>
          <Alert.Description>{tagsError}</Alert.Description>
        </Alert.Root>
      {/if}

      <!-- Tag Browser Panel -->
      {#if selectedImage}
        <Card.Root>
          <Card.Header class="pb-3">
            <Card.Title class="flex items-center gap-2 text-base">
              <Package class="h-4 w-4" />
              {selectedImage.name}
              {#if selectedImage.is_official}
                <Badge variant="default" class="bg-blue-600 text-white text-xs">Official</Badge>
              {/if}
            </Card.Title>
            <Card.Description>{selectedImage.description}</Card.Description>
          </Card.Header>
          <Card.Content class="p-0">
            {#if isLoadingTags}
              <div class="p-4 space-y-3">
                {#each Array(5) as _}
                  <Skeleton class="h-8 w-full" />
                {/each}
              </div>
            {:else if tags.length === 0}
              <div class="p-6 text-center text-muted-foreground">
                No tags found
              </div>
            {:else}
              <Table.Root>
                <Table.Header>
                  <Table.Row>
                    <Table.Head>Tag</Table.Head>
                    <Table.Head>Size</Table.Head>
                    <Table.Head>Updated</Table.Head>
                    <Table.Head class="text-right">Action</Table.Head>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {#each tags as tag (tag.name)}
                    <Table.Row class="hover:bg-muted/50">
                      <Table.Cell>
                        <Badge variant="outline" class="font-mono gap-1">
                          <Tag class="h-3 w-3" />
                          {tag.name}
                        </Badge>
                      </Table.Cell>
                      <Table.Cell class="text-muted-foreground">
                        <div class="flex items-center gap-1 text-sm">
                          <HardDrive class="h-3 w-3" />
                          {formatSize(tag.full_size)}
                        </div>
                      </Table.Cell>
                      <Table.Cell class="text-muted-foreground">
                        <div class="flex items-center gap-1 text-sm">
                          <Calendar class="h-3 w-3" />
                          {formatDate(tag.last_updated)}
                        </div>
                      </Table.Cell>
                      <Table.Cell class="text-right">
                        <Button
                          size="sm"
                          variant="outline"
                          onclick={() => handlePullTag(tag.name)}
                          disabled={pullingTag === tag.name}
                        >
                          {#if pullingTag === tag.name}
                            <RefreshCw class="mr-1 h-3 w-3 animate-spin" />
                            Pulling...
                          {:else}
                            <Download class="mr-1 h-3 w-3" />
                            Pull
                          {/if}
                        </Button>
                      </Table.Cell>
                    </Table.Row>
                  {/each}
                </Table.Body>
              </Table.Root>
            {/if}
          </Card.Content>
        </Card.Root>

      <!-- Search Results Panel -->
      {:else if isSearching}
        <div class="space-y-3">
          {#each Array(5) as _}
            <Skeleton class="h-16 w-full rounded-lg" />
          {/each}
        </div>
      {:else if searchResults.length > 0}
        <div class="space-y-2">
          {#each searchResults as result (result.name)}
            <Card.Root
              class="cursor-pointer hover:bg-muted/50 transition-colors"
            >
              <button
                type="button"
                class="w-full text-left"
                onclick={() => handleSelectImage(result)}
              >
                <Card.Content class="p-4">
                  <div class="flex items-start justify-between gap-4">
                    <div class="min-w-0 flex-1">
                      <div class="flex items-center gap-2 mb-1">
                        <span class="font-medium truncate">{result.name}</span>
                        {#if result.is_official}
                          <Badge variant="default" class="bg-blue-600 text-white text-xs shrink-0">
                            <Shield class="mr-1 h-3 w-3" />
                            Official
                          </Badge>
                        {/if}
                      </div>
                      <p class="text-sm text-muted-foreground line-clamp-2">
                        {result.description || "No description available"}
                      </p>
                    </div>
                    <div class="flex items-center gap-1 text-muted-foreground shrink-0">
                      <Star class="h-3 w-3 text-yellow-500" />
                      <span class="text-sm">{result.star_count}</span>
                    </div>
                  </div>
                </Card.Content>
              </button>
            </Card.Root>
          {/each}
        </div>
      {:else if searchQuery && !isSearching && !searchError}
        <div class="text-center py-8 text-muted-foreground">
          <Package class="mx-auto mb-2 h-10 w-10 opacity-50" />
          <p>No results found for "{searchQuery}"</p>
        </div>
      {:else}
        <div class="text-center py-8 text-muted-foreground">
          <Search class="mx-auto mb-2 h-10 w-10 opacity-50" />
          <p>Search Docker Hub to find images</p>
        </div>
      {/if}
    </div>
  </Sheet.Content>
</Sheet.Root>
