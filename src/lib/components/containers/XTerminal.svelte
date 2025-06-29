<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { Terminal } from "@xterm/xterm";
  import { FitAddon } from "@xterm/addon-fit";
  import { WebLinksAddon } from "@xterm/addon-web-links";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import * as Sheet from "$lib/components/ui/sheet";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { toast } from "svelte-sonner";
  import { TerminalSquare, X, Maximize2, Minimize2 } from "lucide-svelte";
  import "@xterm/xterm/css/xterm.css";

  interface Props {
    containerId: string;
    containerName: string;
    shell?: string;
    mode?: "exec" | "attach";
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const {
    containerId,
    containerName,
    shell = "/bin/sh",
    mode = "exec",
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

  const displayName = $derived(
    containerName.startsWith("/") ? containerName.slice(1) : containerName,
  );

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

    // fit only after the div has actual dimensions
    requestAnimationFrame(() => {
      fitAddon?.fit();
    });

    // keystrokes -> rust pty as raw bytes
    terminal.onData((data: string) => {
      if (sessionId && connected) {
        const encoder = new TextEncoder();
        const bytes = Array.from(encoder.encode(data));
        invoke("write_pty_input_cmd", {
          sessionId,
          data: bytes,
        }).catch((err) => {
          console.error("Failed to write PTY input:", err);
        });
      }
    });

    terminal.onBinary((data: string) => {
      if (sessionId && connected) {
        const bytes = Array.from(data, (c) => c.charCodeAt(0));
        invoke("write_pty_input_cmd", {
          sessionId,
          data: bytes,
        }).catch((err) => {
          console.error("Failed to write PTY binary input:", err);
        });
      }
    });

    // refit + tell the pty whenever the sheet resizes
    resizeObserver = new ResizeObserver(() => {
      requestAnimationFrame(() => {
        if (fitAddon && terminal) {
          fitAddon.fit();
          if (sessionId && connected) {
            invoke("resize_pty_cmd", {
              sessionId,
              cols: terminal.cols,
              rows: terminal.rows,
            }).catch((err) => {
              console.error("Failed to resize PTY:", err);
            });
          }
        }
      });
    });
    resizeObserver.observe(terminalRef);
  }

  async function startSession() {
    if (connecting || connected) return;
    connecting = true;

    try {
      if (mode === "exec") {
        sessionId = await invoke<string>("start_pty_session_cmd", {
          containerId,
          shell,
        });
      } else {
        sessionId = await invoke<string>("attach_container_cmd", {
          containerId,
        });
      }

      // rust streams output back over this event
      const eventName = `pty-output-${sessionId}`;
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

      // pty starts at 80x24, sync it to actual size right away
      if (terminal && sessionId) {
        await invoke("resize_pty_cmd", {
          sessionId,
          cols: terminal.cols,
          rows: terminal.rows,
        }).catch(() => {});
      }

      terminal?.focus();
      toast.success(
        mode === "exec"
          ? `Terminal connected to ${displayName}`
          : `Attached to ${displayName}`,
      );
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
        if (mode === "exec") {
          await invoke("stop_pty_session_cmd", { sessionId });
        } else {
          await invoke("detach_container_cmd", { sessionId });
        }
      } catch (err) {
        console.error("Failed to stop PTY session:", err);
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
      // wait a tick, warna terminalRef ke dimensions 0 aate hai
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
            {mode === "exec" ? "Terminal" : "Attach"} &mdash; {displayName}
          </Sheet.Title>
          {#if connected}
            <Badge variant="default" class="text-xs">Connected</Badge>
          {:else if connecting}
            <Badge variant="secondary" class="text-xs">Connecting...</Badge>
          {:else}
            <Badge variant="outline" class="text-xs">Disconnected</Badge>
          {/if}
        </div>
        <div class="flex items-center gap-1">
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
        Terminal session for container {displayName}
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
