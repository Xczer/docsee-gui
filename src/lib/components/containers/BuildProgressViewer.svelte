<script lang="ts">
  import { onDestroy } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import {
    Terminal,
    Square,
    CheckCircle2,
    XCircle,
    ArrowDown,
    Copy,
    Hammer,
  } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Progress } from "$lib/components/ui/progress";
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Card from "$lib/components/ui/card";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { toast } from "svelte-sonner";

  interface Props {
    tag: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { tag, open, onOpenChange }: Props = $props();

  interface BuildLine {
    line: string;
    stream: string;
    timestamp: number;
  }

  let lines = $state<BuildLine[]>([]);
  let currentStep = $state<number | null>(null);
  let totalSteps = $state<number | null>(null);
  let isFinished = $state(false);
  let isSuccess = $state(false);
  let isStopping = $state(false);
  let autoScrollEnabled = $state(true);
  let scrollViewport = $state<HTMLElement | null>(null);

  const progressPercent = $derived.by(() => {
    if (!currentStep || !totalSteps || totalSteps === 0) return 0;
    return Math.round((currentStep / totalSteps) * 100);
  });

  const statusLabel = $derived.by(() => {
    if (isFinished) return isSuccess ? "Completed" : "Failed";
    if (isStopping) return "Stopping...";
    if (currentStep && totalSteps) return `Step ${currentStep}/${totalSteps}`;
    if (lines.length > 0) return "Building...";
    return "Waiting...";
  });

  // build output streams in over tauri events
  let unlisten: (() => void) | null = null;

  async function setupListener() {
    unlisten = await listen<{
      line: string;
      stream: string;
      step: string | null;
      total_steps: number | null;
      current_step: number | null;
      finished: boolean;
      success: boolean;
      tag: string;
    }>("build-output", (event) => {
      if (event.payload.tag !== tag) return;

      lines = [
        ...lines,
        {
          line: event.payload.line,
          stream: event.payload.stream,
          timestamp: Date.now(),
        },
      ];

      if (event.payload.current_step != null) {
        currentStep = event.payload.current_step;
      }
      if (event.payload.total_steps != null) {
        totalSteps = event.payload.total_steps;
      }

      if (event.payload.finished) {
        isFinished = true;
        isSuccess = event.payload.success;
        isStopping = false;
      }

      if (autoScrollEnabled) {
        scrollToBottom();
      }
    });
  }

  setupListener();

  function scrollToBottom() {
    const el = scrollViewport;
    if (!el) return;
    setTimeout(() => {
      el.scrollTop = el.scrollHeight;
    }, 30);
  }

  async function stopBuild() {
    isStopping = true;
    try {
      await invoke("stop_build_stream_cmd", { tag });
      toast.info("Build cancelled");
      isFinished = true;
      isSuccess = false;
    } catch (err: any) {
      const msg = typeof err === "string" ? err : err.message || "Failed to stop build";
      toast.error(msg);
      isStopping = false;
    }
  }

  async function copyOutput() {
    try {
      const text = lines.map((l) => l.line).join("\n");
      await navigator.clipboard.writeText(text);
      toast.success("Build output copied to clipboard");
    } catch {
      toast.error("Failed to copy output");
    }
  }

  function reset() {
    lines = [];
    currentStep = null;
    totalSteps = null;
    isFinished = false;
    isSuccess = false;
    isStopping = false;
  }

  // fresh start every time dialog opens
  $effect(() => {
    if (open) {
      reset();
    }
  });

  onDestroy(() => {
    if (unlisten) {
      unlisten();
    }
  });
</script>

<Sheet.Root {open} {onOpenChange}>
  <Sheet.Content side="right" class="w-full sm:max-w-3xl flex flex-col">
    <Sheet.Header class="space-y-4 flex-shrink-0">
      <div class="flex items-center justify-between">
        <div class="space-y-1">
          <Sheet.Title class="flex items-center gap-2">
            <Hammer class="h-5 w-5" />
            Build Progress
          </Sheet.Title>
          <Sheet.Description>
            Building image
            <span class="font-mono font-medium">{tag}</span>
          </Sheet.Description>
        </div>

        <div class="flex items-center gap-2">
          {#if isFinished}
            {#if isSuccess}
              <Badge variant="default" class="gap-1 bg-green-600">
                <CheckCircle2 class="h-3 w-3" />
                Success
              </Badge>
            {:else}
              <Badge variant="destructive" class="gap-1">
                <XCircle class="h-3 w-3" />
                Failed
              </Badge>
            {/if}
          {:else}
            <Badge variant="secondary" class="gap-1">
              <span class="h-1.5 w-1.5 rounded-full bg-blue-500 animate-pulse"></span>
              {statusLabel}
            </Badge>
          {/if}
        </div>
      </div>

      {#if totalSteps && totalSteps > 0}
        <div class="space-y-1">
          <div class="flex items-center justify-between text-xs text-muted-foreground">
            <span>Progress</span>
            <span>{progressPercent}%</span>
          </div>
          <Progress value={progressPercent} class="h-2" />
        </div>
      {/if}

      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2">
          {#if !isFinished}
            <Button
              variant="destructive"
              size="sm"
              onclick={stopBuild}
              disabled={isStopping}
            >
              <Square class="mr-2 h-4 w-4" />
              {isStopping ? "Stopping..." : "Cancel Build"}
            </Button>
          {/if}
          <Button
            variant="outline"
            size="sm"
            onclick={copyOutput}
            disabled={lines.length === 0}
          >
            <Copy class="mr-2 h-4 w-4" />
            Copy Output
          </Button>
        </div>
        <div class="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onclick={() => {
              autoScrollEnabled = !autoScrollEnabled;
              if (autoScrollEnabled) scrollToBottom();
            }}
            class="gap-1"
          >
            <ArrowDown class="h-3 w-3" />
            {autoScrollEnabled ? "Auto-scroll ON" : "Auto-scroll OFF"}
          </Button>
        </div>
      </div>
    </Sheet.Header>

    <div class="flex-1 mt-4 min-h-0">
      <Card.Root class="h-full flex flex-col">
        <Card.Header class="pb-3 flex-shrink-0">
          <div class="flex items-center justify-between">
            <Card.Title class="text-base flex items-center gap-2">
              <Terminal class="h-4 w-4" />
              Output
            </Card.Title>
            <span class="text-xs text-muted-foreground">
              {lines.length} lines
            </span>
          </div>
        </Card.Header>

        <Card.Content class="p-0 flex-1 flex flex-col min-h-0">
          {#if lines.length === 0 && !isFinished}
            <div class="flex flex-col items-center justify-center h-64 text-center">
              <Terminal class="mb-4 h-12 w-12 text-muted-foreground/50 animate-pulse" />
              <h3 class="mb-2 text-lg font-semibold">Waiting for build output...</h3>
              <p class="text-sm text-muted-foreground max-w-md">
                Build output will appear here in real-time once the build starts.
              </p>
            </div>
          {:else}
            <div class="flex-1 min-h-0">
              <ScrollArea class="h-full">
                <div
                  bind:this={scrollViewport}
                  class="p-4 font-mono text-xs space-y-0 bg-black/5 dark:bg-black/20"
                >
                  {#each lines as buildLine, index (index)}
                    <div
                      class="flex items-start group hover:bg-muted/30 px-2 py-px rounded min-h-5 {buildLine.stream === 'stderr'
                        ? 'text-red-500 dark:text-red-400'
                        : buildLine.line.startsWith('Step ')
                          ? 'text-blue-600 dark:text-blue-400 font-semibold'
                          : buildLine.line.startsWith('Successfully')
                            ? 'text-green-600 dark:text-green-400 font-semibold'
                            : ''}"
                    >
                      <span class="text-muted-foreground/50 select-none shrink-0 w-8 text-right mr-2">
                        {index + 1}
                      </span>
                      <span class="flex-1 break-all whitespace-pre-wrap leading-relaxed">
                        {buildLine.line}
                      </span>
                    </div>
                  {/each}
                </div>
              </ScrollArea>
            </div>
          {/if}
        </Card.Content>
      </Card.Root>
    </div>

    {#if isFinished}
      <div class="flex-shrink-0 mt-4 rounded-lg border p-3 text-sm {isSuccess
        ? 'border-green-500/50 bg-green-500/10 text-green-700 dark:text-green-400'
        : 'border-red-500/50 bg-red-500/10 text-red-700 dark:text-red-400'}">
        <div class="flex items-center gap-2">
          {#if isSuccess}
            <CheckCircle2 class="h-4 w-4" />
            <span>
              Image <span class="font-mono font-semibold">{tag}</span> built successfully
              {#if totalSteps}({totalSteps} steps){/if}
            </span>
          {:else}
            <XCircle class="h-4 w-4" />
            <span>
              Build failed for <span class="font-mono font-semibold">{tag}</span>.
              Check the output above for details.
            </span>
          {/if}
        </div>
      </div>
    {/if}
  </Sheet.Content>
</Sheet.Root>
