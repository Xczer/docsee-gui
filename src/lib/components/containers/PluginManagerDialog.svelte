<script lang="ts">
  import {
    Puzzle,
    Plus,
    Trash2,
    Settings,
    Zap,
    LayoutDashboard,
    Link,
    ChevronLeft,
    RefreshCw,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Card from "$lib/components/ui/card";
  import * as Tabs from "$lib/components/ui/tabs";
  import * as Select from "$lib/components/ui/select";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Badge } from "$lib/components/ui/badge";
  import { Switch } from "$lib/components/ui/switch";
  import { Textarea } from "$lib/components/ui/textarea";
  import { Separator } from "$lib/components/ui/separator";
  import { ScrollArea } from "$lib/components/ui/scroll-area";

  import {
    pluginsStore,
    type Plugin,
    type PluginWidgetConfig,
    type PluginActionConfig,
  } from "$lib/stores/plugins.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  let activeTab = $state("installed");
  let selectedPlugin = $state<Plugin | null>(null);
  let showAddForm = $state(false);

  // fields for the add-plugin form
  let formName = $state("");
  let formVersion = $state("1.0.0");
  let formDescription = $state("");
  let formAuthor = $state("");
  let formType = $state<"widget" | "action" | "integration">("widget");

  let formWidgetTitle = $state("");
  let formWidgetSize = $state<"small" | "medium" | "large">("medium");
  let formWidgetRefreshInterval = $state(30);
  let formWidgetDataSourceType = $state<"url" | "command">("command");
  let formWidgetDataSourceValue = $state("");
  let formWidgetDisplayType = $state<"text" | "number" | "chart" | "list">("text");

  let formActionLabel = $state("");
  let formActionIcon = $state("");
  let formActionCommand = $state("");
  let formActionTarget = $state<"container" | "image" | "global">("global");

  const canAdd = $derived(
    formName.trim().length > 0 &&
      formDescription.trim().length > 0 &&
      (formType !== "widget" ||
        (formWidgetTitle.trim().length > 0 &&
          formWidgetDataSourceValue.trim().length > 0)) &&
      (formType !== "action" ||
        (formActionLabel.trim().length > 0 &&
          formActionCommand.trim().length > 0)),
  );

  function getTypeIcon(type: Plugin["type"]) {
    switch (type) {
      case "widget":
        return LayoutDashboard;
      case "action":
        return Zap;
      case "integration":
        return Link;
    }
  }

  function getTypeVariant(
    type: Plugin["type"],
  ): "default" | "secondary" | "outline" {
    switch (type) {
      case "widget":
        return "default";
      case "action":
        return "secondary";
      case "integration":
        return "outline";
    }
  }

  function handleToggle(id: string) {
    pluginsStore.togglePlugin(id);
    const plugin = pluginsStore.getPlugin(id);
    if (plugin) {
      toast.success(
        `${plugin.name} ${plugin.enabled ? "enabled" : "disabled"}`,
      );
    }
  }

  function handleRemove(id: string) {
    const plugin = pluginsStore.getPlugin(id);
    if (!plugin) return;
    try {
      pluginsStore.removePlugin(id);
      if (selectedPlugin?.id === id) selectedPlugin = null;
      toast.success(`${plugin.name} removed`);
    } catch (err: any) {
      toast.error(err?.message || "Failed to remove plugin");
    }
  }

  function handleAdd() {
    if (!canAdd) return;

    let widgetConfig: PluginWidgetConfig | undefined;
    let actionConfig: PluginActionConfig | undefined;

    if (formType === "widget") {
      widgetConfig = {
        title: formWidgetTitle.trim(),
        size: formWidgetSize,
        refreshInterval: formWidgetRefreshInterval * 1000,
        dataSource:
          formWidgetDataSourceType === "url"
            ? { type: "url", url: formWidgetDataSourceValue.trim() }
            : {
                type: "command",
                command: formWidgetDataSourceValue.trim(),
              },
        displayType: formWidgetDisplayType,
      };
    }

    if (formType === "action") {
      actionConfig = {
        label: formActionLabel.trim(),
        icon: formActionIcon.trim() || undefined,
        command: formActionCommand.trim(),
        target: formActionTarget,
      };
    }

    pluginsStore.addPlugin({
      name: formName.trim(),
      version: formVersion.trim() || "1.0.0",
      description: formDescription.trim(),
      author: formAuthor.trim() || "Custom",
      enabled: true,
      builtin: false,
      type: formType,
      widgetConfig,
      actionConfig,
    });

    toast.success(`Plugin "${formName.trim()}" added`);
    resetForm();
    showAddForm = false;
  }

  function resetForm() {
    formName = "";
    formVersion = "1.0.0";
    formDescription = "";
    formAuthor = "";
    formType = "widget";
    formWidgetTitle = "";
    formWidgetSize = "medium";
    formWidgetRefreshInterval = 30;
    formWidgetDataSourceType = "command";
    formWidgetDataSourceValue = "";
    formWidgetDisplayType = "text";
    formActionLabel = "";
    formActionIcon = "";
    formActionCommand = "";
    formActionTarget = "global";
  }

  function selectPlugin(plugin: Plugin) {
    selectedPlugin = plugin;
  }

  function backToList() {
    selectedPlugin = null;
  }
</script>

<Dialog.Root
  {open}
  onOpenChange={(value) => {
    selectedPlugin = null;
    showAddForm = false;
    onOpenChange(value);
  }}
>
  <Dialog.Content class="sm:max-w-[700px] max-h-[85vh]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Puzzle class="h-5 w-5" />
        Plugin Manager
      </Dialog.Title>
      <Dialog.Description>
        Manage plugins to extend DocSee with custom widgets, actions, and
        integrations.
      </Dialog.Description>
    </Dialog.Header>

    {#if selectedPlugin}
      <!-- Plugin detail view -->
      <div class="space-y-4 py-2">
        <Button variant="ghost" size="sm" onclick={backToList}>
          <ChevronLeft class="mr-1 h-4 w-4" />
          Back to plugins
        </Button>

        <Card.Root>
          <Card.Header>
            <div class="flex items-start justify-between">
              <div>
                <Card.Title class="flex items-center gap-2">
                  {selectedPlugin.name}
                  {#if selectedPlugin.builtin}
                    <Badge variant="outline" class="text-xs">Built-in</Badge>
                  {/if}
                </Card.Title>
                <Card.Description class="mt-1">
                  {selectedPlugin.description}
                </Card.Description>
              </div>
              <Switch
                checked={selectedPlugin.enabled}
                onCheckedChange={() => handleToggle(selectedPlugin!.id)}
              />
            </div>
          </Card.Header>
          <Card.Content>
            <div class="grid grid-cols-2 gap-4 text-sm">
              <div>
                <span class="text-muted-foreground">Version:</span>
                <span class="ml-2">{selectedPlugin.version}</span>
              </div>
              <div>
                <span class="text-muted-foreground">Author:</span>
                <span class="ml-2">{selectedPlugin.author}</span>
              </div>
              <div>
                <span class="text-muted-foreground">Type:</span>
                <Badge
                  variant={getTypeVariant(selectedPlugin.type)}
                  class="ml-2"
                >
                  {selectedPlugin.type}
                </Badge>
              </div>
              <div>
                <span class="text-muted-foreground">Status:</span>
                <Badge
                  variant={selectedPlugin.enabled ? "default" : "outline"}
                  class="ml-2"
                >
                  {selectedPlugin.enabled ? "Enabled" : "Disabled"}
                </Badge>
              </div>
            </div>

            {#if selectedPlugin.widgetConfig}
              <Separator class="my-4" />
              <div class="space-y-2">
                <h4 class="text-sm font-medium">Widget Configuration</h4>
                <div class="grid grid-cols-2 gap-2 text-sm">
                  <div>
                    <span class="text-muted-foreground">Title:</span>
                    <span class="ml-1"
                      >{selectedPlugin.widgetConfig.title}</span
                    >
                  </div>
                  <div>
                    <span class="text-muted-foreground">Size:</span>
                    <span class="ml-1">{selectedPlugin.widgetConfig.size}</span>
                  </div>
                  <div>
                    <span class="text-muted-foreground">Display:</span>
                    <span class="ml-1"
                      >{selectedPlugin.widgetConfig.displayType}</span
                    >
                  </div>
                  <div>
                    <span class="text-muted-foreground">Refresh:</span>
                    <span class="ml-1">
                      {selectedPlugin.widgetConfig.refreshInterval
                        ? `${selectedPlugin.widgetConfig.refreshInterval / 1000}s`
                        : "Manual"}
                    </span>
                  </div>
                </div>
                <div class="text-sm">
                  <span class="text-muted-foreground">Data source:</span>
                  <code
                    class="ml-1 rounded bg-muted px-1.5 py-0.5 text-xs font-mono"
                  >
                    {selectedPlugin.widgetConfig.dataSource.type === "url"
                      ? selectedPlugin.widgetConfig.dataSource.url
                      : selectedPlugin.widgetConfig.dataSource.command}
                  </code>
                </div>
              </div>
            {/if}

            {#if selectedPlugin.actionConfig}
              <Separator class="my-4" />
              <div class="space-y-2">
                <h4 class="text-sm font-medium">Action Configuration</h4>
                <div class="grid grid-cols-2 gap-2 text-sm">
                  <div>
                    <span class="text-muted-foreground">Label:</span>
                    <span class="ml-1"
                      >{selectedPlugin.actionConfig.label}</span
                    >
                  </div>
                  <div>
                    <span class="text-muted-foreground">Target:</span>
                    <Badge variant="outline" class="ml-1">
                      {selectedPlugin.actionConfig.target}
                    </Badge>
                  </div>
                </div>
                <div class="text-sm">
                  <span class="text-muted-foreground">Command:</span>
                  <code
                    class="ml-1 rounded bg-muted px-1.5 py-0.5 text-xs font-mono"
                  >
                    {selectedPlugin.actionConfig.command}
                  </code>
                </div>
              </div>
            {/if}
          </Card.Content>
          {#if !selectedPlugin.builtin}
            <Card.Footer>
              <Button
                variant="destructive"
                size="sm"
                onclick={() => handleRemove(selectedPlugin!.id)}
              >
                <Trash2 class="mr-2 h-4 w-4" />
                Remove Plugin
              </Button>
            </Card.Footer>
          {/if}
        </Card.Root>
      </div>
    {:else}
      <!-- Plugin list view -->
      <Tabs.Root bind:value={activeTab}>
        <div class="flex items-center justify-between">
          <Tabs.List>
            <Tabs.Trigger value="installed" class="gap-1.5">
              <Puzzle class="h-4 w-4" />
              Installed ({pluginsStore.plugins.length})
            </Tabs.Trigger>
            <Tabs.Trigger value="builtin" class="gap-1.5">
              <Settings class="h-4 w-4" />
              Built-in ({pluginsStore.builtinPlugins.length})
            </Tabs.Trigger>
          </Tabs.List>
          <Button
            variant="outline"
            size="sm"
            onclick={() => (showAddForm = !showAddForm)}
          >
            <Plus class="mr-2 h-4 w-4" />
            Add Plugin
          </Button>
        </div>

        <!-- Add plugin form -->
        {#if showAddForm}
          <div class="mt-4 space-y-4 rounded-lg border p-4">
            <h4 class="text-sm font-medium">Create Custom Plugin</h4>

            <div class="grid grid-cols-2 gap-3">
              <div class="space-y-1">
                <Label for="plugin-name">Name</Label>
                <Input
                  id="plugin-name"
                  placeholder="My Plugin"
                  bind:value={formName}
                />
              </div>
              <div class="space-y-1">
                <Label for="plugin-version">Version</Label>
                <Input
                  id="plugin-version"
                  placeholder="1.0.0"
                  bind:value={formVersion}
                />
              </div>
            </div>

            <div class="space-y-1">
              <Label for="plugin-description">Description</Label>
              <Textarea
                id="plugin-description"
                placeholder="What does this plugin do?"
                bind:value={formDescription}
                rows={2}
              />
            </div>

            <div class="grid grid-cols-2 gap-3">
              <div class="space-y-1">
                <Label for="plugin-author">Author</Label>
                <Input
                  id="plugin-author"
                  placeholder="Your name"
                  bind:value={formAuthor}
                />
              </div>
              <div class="space-y-1">
                <Label for="plugin-type">Type</Label>
                <Select.Root type="single" bind:value={formType}>
                  <Select.Trigger class="w-full">
                    <span class="capitalize">{formType}</span>
                  </Select.Trigger>
                  <Select.Content>
                    <Select.Item value="widget">Widget</Select.Item>
                    <Select.Item value="action">Action</Select.Item>
                    <Select.Item value="integration">Integration</Select.Item>
                  </Select.Content>
                </Select.Root>
              </div>
            </div>

            <!-- Widget-specific config -->
            {#if formType === "widget"}
              <Separator />
              <h4 class="text-sm font-medium">Widget Configuration</h4>
              <div class="grid grid-cols-2 gap-3">
                <div class="space-y-1">
                  <Label for="widget-title">Widget Title</Label>
                  <Input
                    id="widget-title"
                    placeholder="Dashboard Widget Title"
                    bind:value={formWidgetTitle}
                  />
                </div>
                <div class="space-y-1">
                  <Label for="widget-size">Size</Label>
                  <Select.Root type="single" bind:value={formWidgetSize}>
                    <Select.Trigger class="w-full">
                      <span class="capitalize">{formWidgetSize}</span>
                    </Select.Trigger>
                    <Select.Content>
                      <Select.Item value="small">Small</Select.Item>
                      <Select.Item value="medium">Medium</Select.Item>
                      <Select.Item value="large">Large</Select.Item>
                    </Select.Content>
                  </Select.Root>
                </div>
              </div>
              <div class="grid grid-cols-2 gap-3">
                <div class="space-y-1">
                  <Label for="widget-display">Display Type</Label>
                  <Select.Root type="single" bind:value={formWidgetDisplayType}>
                    <Select.Trigger class="w-full">
                      <span class="capitalize">{formWidgetDisplayType}</span>
                    </Select.Trigger>
                    <Select.Content>
                      <Select.Item value="text">Text</Select.Item>
                      <Select.Item value="number">Number</Select.Item>
                      <Select.Item value="chart">Chart</Select.Item>
                      <Select.Item value="list">List</Select.Item>
                    </Select.Content>
                  </Select.Root>
                </div>
                <div class="space-y-1">
                  <Label for="widget-refresh">Refresh (seconds)</Label>
                  <Input
                    id="widget-refresh"
                    type="number"
                    min={5}
                    max={3600}
                    bind:value={formWidgetRefreshInterval}
                  />
                </div>
              </div>
              <div class="space-y-1">
                <Label>Data Source</Label>
                <div class="flex gap-2">
                  <Select.Root
                    type="single"
                    bind:value={formWidgetDataSourceType}
                  >
                    <Select.Trigger class="w-[120px]">
                      <span class="capitalize">{formWidgetDataSourceType}</span>
                    </Select.Trigger>
                    <Select.Content>
                      <Select.Item value="command">Command</Select.Item>
                      <Select.Item value="url">URL</Select.Item>
                    </Select.Content>
                  </Select.Root>
                  <Input
                    placeholder={formWidgetDataSourceType === "url"
                      ? "https://api.example.com/data"
                      : "docker stats --no-stream"}
                    bind:value={formWidgetDataSourceValue}
                    class="flex-1"
                  />
                </div>
              </div>
            {/if}

            <!-- Action-specific config -->
            {#if formType === "action"}
              <Separator />
              <h4 class="text-sm font-medium">Action Configuration</h4>
              <div class="grid grid-cols-2 gap-3">
                <div class="space-y-1">
                  <Label for="action-label">Button Label</Label>
                  <Input
                    id="action-label"
                    placeholder="Run Action"
                    bind:value={formActionLabel}
                  />
                </div>
                <div class="space-y-1">
                  <Label for="action-target">Target</Label>
                  <Select.Root type="single" bind:value={formActionTarget}>
                    <Select.Trigger class="w-full">
                      <span class="capitalize">{formActionTarget}</span>
                    </Select.Trigger>
                    <Select.Content>
                      <Select.Item value="global">Global</Select.Item>
                      <Select.Item value="container">Container</Select.Item>
                      <Select.Item value="image">Image</Select.Item>
                    </Select.Content>
                  </Select.Root>
                </div>
              </div>
              <div class="grid grid-cols-2 gap-3">
                <div class="space-y-1">
                  <Label for="action-command">Shell Command</Label>
                  <Input
                    id="action-command"
                    placeholder="docker system prune -f"
                    bind:value={formActionCommand}
                  />
                </div>
                <div class="space-y-1">
                  <Label for="action-icon">Icon (optional)</Label>
                  <Input
                    id="action-icon"
                    placeholder="e.g. Trash2, RefreshCw"
                    bind:value={formActionIcon}
                  />
                </div>
              </div>
            {/if}

            <div class="flex justify-end gap-2">
              <Button
                variant="outline"
                size="sm"
                onclick={() => {
                  showAddForm = false;
                  resetForm();
                }}
              >
                Cancel
              </Button>
              <Button size="sm" disabled={!canAdd} onclick={handleAdd}>
                <Plus class="mr-2 h-4 w-4" />
                Add Plugin
              </Button>
            </div>
          </div>
        {/if}

        <Tabs.Content value="installed" class="mt-4">
          <ScrollArea class="max-h-[400px]">
            <div class="grid gap-3">
              {#each pluginsStore.plugins as plugin (plugin.id)}
                {@const TypeIcon = getTypeIcon(plugin.type)}
                <Card.Root
                  class="cursor-pointer transition-colors hover:bg-muted/30"
                >
                  <Card.Content class="p-4">
                    <div class="flex items-start justify-between">
                      <button
                        type="button"
                        class="flex flex-1 items-start gap-3 text-left"
                        onclick={() => selectPlugin(plugin)}
                      >
                        <div
                          class="mt-0.5 flex h-9 w-9 items-center justify-center rounded-lg bg-muted"
                        >
                          <TypeIcon class="h-5 w-5" />
                        </div>
                        <div class="flex-1">
                          <div class="flex items-center gap-2">
                            <span class="text-sm font-medium">
                              {plugin.name}
                            </span>
                            <Badge
                              variant={getTypeVariant(plugin.type)}
                              class="text-xs"
                            >
                              {plugin.type}
                            </Badge>
                            {#if plugin.builtin}
                              <Badge variant="outline" class="text-xs">
                                Built-in
                              </Badge>
                            {/if}
                          </div>
                          <p
                            class="mt-0.5 text-xs text-muted-foreground line-clamp-1"
                          >
                            {plugin.description}
                          </p>
                          <p class="mt-0.5 text-xs text-muted-foreground">
                            v{plugin.version} by {plugin.author}
                          </p>
                        </div>
                      </button>
                      <div class="flex items-center gap-2">
                        <Switch
                          checked={plugin.enabled}
                          onCheckedChange={() => handleToggle(plugin.id)}
                        />
                        {#if !plugin.builtin}
                          <Button
                            variant="ghost"
                            size="sm"
                            class="h-8 w-8 p-0 text-destructive hover:text-destructive"
                            onclick={() => handleRemove(plugin.id)}
                          >
                            <Trash2 class="h-4 w-4" />
                          </Button>
                        {/if}
                      </div>
                    </div>
                  </Card.Content>
                </Card.Root>
              {/each}

              {#if pluginsStore.plugins.length === 0}
                <div
                  class="py-8 text-center text-sm text-muted-foreground"
                >
                  No plugins installed. Click "Add Plugin" to create one.
                </div>
              {/if}
            </div>
          </ScrollArea>
        </Tabs.Content>

        <Tabs.Content value="builtin" class="mt-4">
          <ScrollArea class="max-h-[400px]">
            <div class="grid gap-3">
              {#each pluginsStore.builtinPlugins as plugin (plugin.id)}
                {@const TypeIcon = getTypeIcon(plugin.type)}
                <Card.Root
                  class="cursor-pointer transition-colors hover:bg-muted/30"
                >
                  <Card.Content class="p-4">
                    <div class="flex items-start justify-between">
                      <button
                        type="button"
                        class="flex flex-1 items-start gap-3 text-left"
                        onclick={() => selectPlugin(plugin)}
                      >
                        <div
                          class="mt-0.5 flex h-9 w-9 items-center justify-center rounded-lg bg-muted"
                        >
                          <TypeIcon class="h-5 w-5" />
                        </div>
                        <div class="flex-1">
                          <div class="flex items-center gap-2">
                            <span class="text-sm font-medium">
                              {plugin.name}
                            </span>
                            <Badge
                              variant={getTypeVariant(plugin.type)}
                              class="text-xs"
                            >
                              {plugin.type}
                            </Badge>
                            <Badge variant="outline" class="text-xs">
                              Built-in
                            </Badge>
                          </div>
                          <p
                            class="mt-0.5 text-xs text-muted-foreground line-clamp-2"
                          >
                            {plugin.description}
                          </p>
                        </div>
                      </button>
                      <Switch
                        checked={plugin.enabled}
                        onCheckedChange={() => handleToggle(plugin.id)}
                      />
                    </div>
                  </Card.Content>
                </Card.Root>
              {/each}
            </div>
          </ScrollArea>
        </Tabs.Content>
      </Tabs.Root>
    {/if}

    <Dialog.Footer>
      <Button variant="outline" onclick={() => onOpenChange(false)}>
        Close
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
