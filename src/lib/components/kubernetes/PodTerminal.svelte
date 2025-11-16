<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { Terminal } from "@xterm/xterm";
  import { FitAddon } from "@xterm/addon-fit";
  import { WebLinksAddon } from "@xterm/addon-web-links";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { startK8sExec, writeK8sExecInput, stopK8sExec } from "$lib/services/k8s-commands";
  import * as Sheet from "$lib/components/ui/sheet";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { toast } from "svelte-sonner";
  import { TerminalSquare } from "lucide-svelte";
  import "@xterm/xterm/css/xterm.css";

  interface Props {
    namespace: string;
    podName: string;
    containerName?: string;
    containers?: string[];
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const {
    namespace,
    podName,
    containerName,
    containers = [],
    open,
    onOpenChange,
  }: Props = $props();

  let terminalRef: HTMLDivElement | undefined = $state();
  let terminal: Terminal | undefined = $state();
  let fitAddon: FitAddon | undefined = $state();
  let sessionId: string | undefined = $state();
  let unlisten: UnlistenFn | undefined = $state();
  let connected = $state(false);
  let connecting = $state(false);
  let resizeObserver: ResizeObserver | undefined = $state();
  let selectedShell = $state("/bin/sh");
  let selectedContainer = $state(containerName || (containers.length > 0 ? containers[0] : undefined));

  const shells = ["/bin/sh", "/bin/bash", "/bin/zsh"];

  function createTerminal() {
    if (!terminalRef) return;

    terminal = new Terminal({
      cursorBlink: true,
      cursorStyle: "block",
      fontSize: 14,
      fontFamily: '"JetBrains Mono", "Fira Code", "Cascadia Code", Menlo, monospace',
      theme: {
        background: "#1a1b26",
        foreground: "#a9b1d6",
        cursor: "#c0caf5",
        selectionBackground: "#33467c",
        selectionForeground: "#c0caf5",
        black: "#15161e",
        red: "#f7768e",
        green: "#9ece6a",
        yellow: "#e0af68",
        blue: "#7aa2f7",
        magenta: "#bb9af7",
        cyan: "#7dcfff",
        white: "#a9b1d6",
        brightBlack: "#414868",
        brightRed: "#f7768e",
        brightGreen: "#9ece6a",
        brightYellow: "#e0af68",
        brightBlue: "#7aa2f7",
        brightMagenta: "#bb9af7",
        brightCyan: "#7dcfff",
        brightWhite: "#c0caf5",
      },
      scrollback: 10000,
      allowProposedApi: true,
    });

    fitAddon = new FitAddon();
    terminal.loadAddon(fitAddon);
    terminal.loadAddon(new WebLinksAddon());

    terminal.open(terminalRef);

    requestAnimationFrame(() => {
      fitAddon?.fit();
    });

    // keystrokes -> kubectl exec stdin
    terminal.onData((data: string) => {
      if (sessionId && connected) {
        const encoder = new TextEncoder();
        const bytes = Array.from(encoder.encode(data));
        writeK8sExecInput(sessionId, bytes).catch((err) => {
          console.error("Failed to write K8s exec input:", err);
        });
      }
    });

    terminal.onBinary((data: string) => {
      if (sessionId && connected) {
        const bytes = Array.from(data, (c) => c.charCodeAt(0));
        writeK8sExecInput(sessionId, bytes).catch((err) => {
          console.error("Failed to write K8s exec binary input:", err);
        });
      }
    });

    resizeObserver = new ResizeObserver(() => {
      requestAnimationFrame(() => {
        if (fitAddon && terminal) {
          fitAddon.fit();
        }
      });
    });
    resizeObserver.observe(terminalRef);
  }

  async function startSession() {
    if (connecting || connected) return;
    connecting = true;

    try {
      sessionId = await startK8sExec(
        namespace,
        podName,
        selectedContainer,
        selectedShell,
      );

      const eventName = `k8s-exec-output-${sessionId}`;
      unlisten = await listen<{ session_id: string; data: number[] }>(
        eventName,
        (event) => {
          if (terminal) {
            const bytes = new Uint8Array(event.payload.data);
            terminal.write(bytes);
          }
        },
      );

      connected = true;
      connecting = false;

      terminal?.focus();
      toast.success(`Terminal connected to pod ${podName}`);
    } catch (err) {
      connecting = false;
      const message = err instanceof Error ? err.message : String(err);
      toast.error(`Failed to start terminal: ${message}`);
      terminal?.writeln(`\r\n\x1b[31mFailed to connect: ${message}\x1b[0m`);
    }
  }

  async function stopSession() {
    if (unlisten) {
      unlisten();
      unlisten = undefined;
    }

    if (sessionId) {
      try {
        await stopK8sExec(sessionId);
      } catch (err) {
        console.error("Failed to stop K8s exec session:", err);
      }
      sessionId = undefined;
    }

    connected = false;
  }

  function cleanup() {
    resizeObserver?.disconnect();
    resizeObserver = undefined;
    stopSession();
    terminal?.dispose();
    terminal = undefined;
    fitAddon = undefined;
  }

  function handleOpenChange(isOpen: boolean) {
    if (!isOpen) {
      cleanup();
    }
    onOpenChange(isOpen);
  }

  $effect(() => {
    if (open && terminalRef && !terminal) {
      const timer = setTimeout(() => {
        createTerminal();
        startSession();
      }, 100);
      return () => clearTimeout(timer);
    }
  });

  onDestroy(() => {
    cleanup();
  });
</script>

<Sheet.Root {open} onOpenChange={handleOpenChange}>
  <Sheet.Content
    side="bottom"
    class="h-[70vh] max-h-[70vh] flex flex-col p-0"
  >
    <Sheet.Header class="flex-none px-4 pt-4 pb-2">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2">
          <TerminalSquare class="h-5 w-5 text-muted-foreground" />
          <Sheet.Title class="text-sm font-medium">
            Pod Terminal &mdash; {podName}
          </Sheet.Title>
          {#if connected}
            <Badge variant="default" class="text-xs">Connected</Badge>
          {:else if connecting}
            <Badge variant="secondary" class="text-xs">Connecting...</Badge>
          {:else}
            <Badge variant="outline" class="text-xs">Disconnected</Badge>
          {/if}
        </div>
        <div class="flex items-center gap-2">
          <!-- Shell selector -->
          <select
            bind:value={selectedShell}
            disabled={connected || connecting}
            class="h-8 rounded-md border border-input bg-background px-2 text-xs"
          >
            {#each shells as sh}
              <option value={sh}>{sh}</option>
            {/each}
          </select>
          <!-- Container selector -->
          {#if containers.length > 1}
            <select
              bind:value={selectedContainer}
              disabled={connected || connecting}
              class="h-8 rounded-md border border-input bg-background px-2 text-xs"
            >
              {#each containers as c}
                <option value={c}>{c}</option>
              {/each}
            </select>
          {/if}
          {#if !connected && !connecting}
            <Button
              variant="ghost"
              size="sm"
              onclick={() => {
                if (terminal) {
                  terminal.clear();
                  startSession();
                }
              }}
            >
              Reconnect
            </Button>
          {/if}
        </div>
      </div>
      <Sheet.Description class="sr-only">
        Terminal session for pod {podName} in namespace {namespace}
      </Sheet.Description>
    </Sheet.Header>

    <div class="flex-1 min-h-0 px-2 pb-2">
      <div
        bind:this={terminalRef}
        class="h-full w-full rounded-md overflow-hidden"
        style="background-color: #1a1b26;"
      ></div>
    </div>
  </Sheet.Content>
</Sheet.Root>
