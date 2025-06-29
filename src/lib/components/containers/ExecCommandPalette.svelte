<script lang="ts">
  import {
    Terminal,
    Play,
    Trash2,
    Star,
    Clock,
    Globe,
    Save,
    Loader2,
    Copy,
    X,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Sheet from "$lib/components/ui/sheet";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Separator } from "$lib/components/ui/separator";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { Checkbox } from "$lib/components/ui/checkbox";

  import { invoke } from "@tauri-apps/api/core";
  import {
    execHistoryStore,
    type SavedCommand,
  } from "$lib/stores/exec-history.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    containerId: string;
    containerName: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { containerId, containerName, open, onOpenChange }: Props = $props();

  // biome-ignore lint/style/useConst: svelte binding
  let commandInput = $state("");
  // biome-ignore lint/style/useConst: svelte binding
  let commandLabel = $state("");
  // biome-ignore lint/style/useConst: svelte binding
  let saveAsGlobal = $state(false);
  let isExecuting = $state(false);
  let output = $state<string | null>(null);
  let outputError = $state<string | null>(null);
  // biome-ignore lint/style/useConst: svelte binding
  let showSaveForm = $state(false);

  const containerCommands = $derived(
    execHistoryStore.getCommandsForContainer(containerId),
  );
  const recentCommands = $derived(execHistoryStore.getRecentCommands(10));
  const globalCommands = $derived(execHistoryStore.globalCommands);

  const suggestions = $derived.by(() => {
    if (!commandInput.trim()) return [];
    const term = commandInput.toLowerCase();
    return containerCommands
      .filter((c) => c.command.toLowerCase().includes(term))
      .slice(0, 5);
  });

  // split respecting quotes so "ls -la '/some dir'" doesnt break
  function parseCommand(cmd: string): string[] {
    const parts: string[] = [];
    let current = "";
    let inSingleQuote = false;
    let inDoubleQuote = false;

    for (let i = 0; i < cmd.length; i++) {
      const ch = cmd[i];

      if (ch === "'" && !inDoubleQuote) {
        inSingleQuote = !inSingleQuote;
      } else if (ch === '"' && !inSingleQuote) {
        inDoubleQuote = !inDoubleQuote;
      } else if (ch === " " && !inSingleQuote && !inDoubleQuote) {
        if (current) {
          parts.push(current);
          current = "";
        }
      } else {
        current += ch;
      }
    }

    if (current) parts.push(current);
    return parts;
  }

  async function executeCommand(cmd?: string) {
    const command = cmd ?? commandInput.trim();
    if (!command) return;

    try {
      isExecuting = true;
      output = null;
      outputError = null;

      const cmdParts = parseCommand(command);

      const result: string = await invoke("exec_container_cmd", {
        id: containerId,
        cmd: cmdParts,
        interactive: false,
        tty: false,
      });

      output = result;

      execHistoryStore.addCommand(containerId, command);

      toast.success("Command executed successfully");
    } catch (err: any) {
      console.error("Failed to execute command:", err);
      outputError = typeof err === "string" ? err : err.message || "Execution failed";
      toast.error("Command execution failed");
    } finally {
      isExecuting = false;
    }
  }

  function saveCommand() {
    const command = commandInput.trim();
    if (!command) return;

    if (saveAsGlobal) {
      execHistoryStore.addGlobalCommand(command, commandLabel || undefined);
    } else {
      execHistoryStore.addCommand(
        containerId,
        command,
        commandLabel || undefined,
      );
    }

    showSaveForm = false;
    commandLabel = "";
    saveAsGlobal = false;
    toast.success("Command saved");
  }

  function selectCommand(cmd: SavedCommand) {
    commandInput = cmd.command;
  }

  function deleteCommand(cmd: SavedCommand, isGlobal: boolean) {
    if (isGlobal) {
      execHistoryStore.removeGlobalCommand(cmd.id);
    } else {
      execHistoryStore.removeCommand(containerId, cmd.id);
    }
    toast.success("Command removed");
  }

  async function copyOutput() {
    const text = output ?? outputError;
    if (!text) return;

    try {
      await navigator.clipboard.writeText(text);
      toast.success("Output copied to clipboard");
    } catch {
      toast.error("Failed to copy");
    }
  }

  // enter runs, shift+enter for newline
  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      executeCommand();
    }
  }

  function formatRelativeTime(timestamp: number): string {
    const diff = Date.now() - timestamp;
    const seconds = Math.floor(diff / 1000);
    if (seconds < 60) return "just now";
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return `${minutes}m ago`;
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return `${hours}h ago`;
    const days = Math.floor(hours / 24);
    return `${days}d ago`;
  }
</script>

<Sheet.Root {open} {onOpenChange}>
  <Sheet.Content side="right" class="w-full sm:max-w-3xl flex flex-col">
    <Sheet.Header class="space-y-4 flex-shrink-0">
      <div class="space-y-1">
        <Sheet.Title class="flex items-center gap-2">
          <Terminal class="h-5 w-5" />
          Execute Command
        </Sheet.Title>
        <Sheet.Description>
          Run commands in <span class="font-mono font-medium"
            >{containerName}</span
          >
        </Sheet.Description>
      </div>

      <!-- Command Input -->
      <div class="space-y-3">
        <div class="relative">
          <Terminal
            class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground"
          />
          <Input
            placeholder="Enter command (e.g., ls -la /app)"
            bind:value={commandInput}
            onkeydown={handleKeydown}
            class="pl-10 pr-24 font-mono"
            disabled={isExecuting}
          />
          <div class="absolute right-2 top-1/2 -translate-y-1/2 flex gap-1">
            <Button
              variant="ghost"
              size="icon"
              class="h-7 w-7"
              onclick={() => (showSaveForm = !showSaveForm)}
              disabled={!commandInput.trim()}
              title="Save command"
            >
              <Save class="h-3.5 w-3.5" />
            </Button>
            <Button
              size="sm"
              class="h-7 px-3"
              onclick={() => executeCommand()}
              disabled={isExecuting || !commandInput.trim()}
            >
              {#if isExecuting}
                <Loader2 class="mr-1 h-3.5 w-3.5 animate-spin" />
              {:else}
                <Play class="mr-1 h-3.5 w-3.5" />
              {/if}
              Run
            </Button>
          </div>
        </div>

        <!-- Autocomplete Suggestions -->
        {#if suggestions.length > 0 && commandInput.trim()}
          <div
            class="border rounded-md bg-popover shadow-md overflow-hidden"
          >
            {#each suggestions as suggestion (suggestion.id)}
              <button
                class="w-full text-left px-3 py-2 text-sm font-mono hover:bg-muted/50 flex items-center justify-between"
                onclick={() => selectCommand(suggestion)}
              >
                <span class="truncate">{suggestion.command}</span>
                {#if suggestion.label}
                  <Badge variant="secondary" class="ml-2 text-xs shrink-0"
                    >{suggestion.label}</Badge
                  >
                {/if}
              </button>
            {/each}
          </div>
        {/if}

        <!-- Save Form -->
        {#if showSaveForm}
          <div
            class="border rounded-md p-3 bg-muted/30 space-y-3"
          >
            <div class="flex items-center justify-between">
              <Label class="text-sm font-medium">Save Command</Label>
              <Button
                variant="ghost"
                size="icon"
                class="h-6 w-6"
                onclick={() => (showSaveForm = false)}
              >
                <X class="h-3.5 w-3.5" />
              </Button>
            </div>
            <Input
              placeholder="Label (optional, e.g. 'Check logs')"
              bind:value={commandLabel}
              class="text-sm"
            />
            <div class="flex items-center justify-between">
              <div class="flex items-center space-x-2">
                <Checkbox id="save-global" bind:checked={saveAsGlobal} />
                <Label for="save-global" class="text-sm"
                  >Save as global (available for all containers)</Label
                >
              </div>
              <Button size="sm" onclick={saveCommand}>
                <Save class="mr-1 h-3.5 w-3.5" />
                Save
              </Button>
            </div>
          </div>
        {/if}
      </div>
    </Sheet.Header>

    <!-- Content -->
    <div class="flex-1 mt-6 min-h-0 flex flex-col gap-4">
      <!-- Output Section -->
      {#if output !== null || outputError !== null}
        <div class="flex-shrink-0">
          <div class="flex items-center justify-between mb-2">
            <Label class="text-sm font-medium">Output</Label>
            <Button
              variant="ghost"
              size="sm"
              onclick={copyOutput}
              class="h-7"
            >
              <Copy class="mr-1 h-3.5 w-3.5" />
              Copy
            </Button>
          </div>
          <div
            class="max-h-64 overflow-auto rounded-md border bg-muted/30 p-3"
          >
            <pre
              class="text-sm font-mono whitespace-pre-wrap break-all {outputError ? 'text-destructive' : ''}"
            >{output ?? outputError}</pre>
          </div>
        </div>

        <Separator />
      {/if}

      <!-- Saved Commands -->
      <div class="flex-1 min-h-0">
        <ScrollArea class="h-full">
          <div class="space-y-6 p-1">
            <!-- Container-Specific Commands -->
            {#if containerCommands.length > 0}
              <div class="space-y-2">
                <div class="flex items-center gap-2">
                  <Star class="h-4 w-4 text-muted-foreground" />
                  <Label class="text-sm font-medium">Saved Commands</Label>
                  <Badge variant="secondary" class="text-xs"
                    >{containerCommands.length}</Badge
                  >
                </div>
                <div class="space-y-1">
                  {#each containerCommands as cmd (cmd.id)}
                    {@const isGlobal = globalCommands.some(
                      (g) => g.id === cmd.id,
                    )}
                    <div
                      class="flex items-center gap-2 group px-2 py-1.5 rounded hover:bg-muted/50"
                    >
                      {#if isGlobal}
                        <Globe
                          class="h-3.5 w-3.5 text-muted-foreground shrink-0"
                        />
                      {/if}
                      <button
                        class="flex-1 text-left font-mono text-sm truncate"
                        onclick={() => selectCommand(cmd)}
                        title={cmd.command}
                      >
                        {cmd.command}
                      </button>
                      {#if cmd.label}
                        <Badge variant="outline" class="text-xs shrink-0"
                          >{cmd.label}</Badge
                        >
                      {/if}
                      <span
                        class="text-xs text-muted-foreground shrink-0"
                        title="Used {cmd.useCount} time{cmd.useCount !== 1
                          ? 's'
                          : ''}"
                      >
                        {cmd.useCount}x
                      </span>
                      <div
                        class="flex gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity shrink-0"
                      >
                        <Button
                          variant="ghost"
                          size="icon"
                          class="h-6 w-6"
                          onclick={() => executeCommand(cmd.command)}
                          disabled={isExecuting}
                          title="Run"
                        >
                          <Play class="h-3 w-3" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon"
                          class="h-6 w-6 text-destructive"
                          onclick={() => deleteCommand(cmd, isGlobal)}
                          title="Delete"
                        >
                          <Trash2 class="h-3 w-3" />
                        </Button>
                      </div>
                    </div>
                  {/each}
                </div>
              </div>
            {/if}

            <Separator />

            <!-- Recent Commands (across all containers) -->
            {#if recentCommands.length > 0}
              <div class="space-y-2">
                <div class="flex items-center gap-2">
                  <Clock class="h-4 w-4 text-muted-foreground" />
                  <Label class="text-sm font-medium">Recent Commands</Label>
                </div>
                <div class="space-y-1">
                  {#each recentCommands as cmd (cmd.id)}
                    <div
                      class="flex items-center gap-2 group px-2 py-1.5 rounded hover:bg-muted/50"
                    >
                      <button
                        class="flex-1 text-left font-mono text-sm truncate text-muted-foreground"
                        onclick={() => selectCommand(cmd)}
                        title={cmd.command}
                      >
                        {cmd.command}
                      </button>
                      <span class="text-xs text-muted-foreground shrink-0">
                        {formatRelativeTime(cmd.lastUsed)}
                      </span>
                      <Button
                        variant="ghost"
                        size="icon"
                        class="h-6 w-6 opacity-0 group-hover:opacity-100 transition-opacity"
                        onclick={() => executeCommand(cmd.command)}
                        disabled={isExecuting}
                        title="Run"
                      >
                        <Play class="h-3 w-3" />
                      </Button>
                    </div>
                  {/each}
                </div>
              </div>
            {/if}

            <!-- Empty State -->
            {#if containerCommands.length === 0 && recentCommands.length === 0}
              <div
                class="flex flex-col items-center justify-center h-48 text-center"
              >
                <Terminal
                  class="mb-4 h-12 w-12 text-muted-foreground/50"
                />
                <h3 class="mb-2 text-lg font-semibold">No saved commands</h3>
                <p class="text-sm text-muted-foreground max-w-md">
                  Execute a command above and save it for quick access later.
                  Common commands like <code class="font-mono text-xs bg-muted px-1 py-0.5 rounded">ls</code>,
                  <code class="font-mono text-xs bg-muted px-1 py-0.5 rounded">env</code>, or
                  <code class="font-mono text-xs bg-muted px-1 py-0.5 rounded">cat /etc/os-release</code>
                  are great candidates.
                </p>
              </div>
            {/if}
          </div>
        </ScrollArea>
      </div>
    </div>
  </Sheet.Content>
</Sheet.Root>
