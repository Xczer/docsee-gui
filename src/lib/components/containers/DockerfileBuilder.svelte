<script lang="ts">
  import {
    Plus, Trash2, Copy, Download, ChevronUp, ChevronDown,
    FileText, Hammer
  } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Separator } from "$lib/components/ui/separator";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import * as Card from "$lib/components/ui/card";
  import * as Select from "$lib/components/ui/select";
  import { toast } from "svelte-sonner";
  import { searchRegistry } from "$lib/services/tauri-commands";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  type InstructionType =
    | "FROM" | "RUN" | "COPY" | "ADD" | "WORKDIR" | "ENV"
    | "EXPOSE" | "CMD" | "ENTRYPOINT" | "VOLUME" | "ARG"
    | "LABEL" | "USER" | "HEALTHCHECK";

  interface DockerfileInstruction {
    id: string;
    type: InstructionType;
    config: Record<string, any>;
  }

  const instructionPalette: { type: InstructionType; label: string; description: string; icon: string }[] = [
    { type: "FROM", label: "FROM", description: "Base image", icon: "box" },
    { type: "RUN", label: "RUN", description: "Execute command", icon: "terminal" },
    { type: "COPY", label: "COPY", description: "Copy files", icon: "folder" },
    { type: "ADD", label: "ADD", description: "Add files/URLs", icon: "folder" },
    { type: "WORKDIR", label: "WORKDIR", description: "Set working directory", icon: "folder" },
    { type: "ENV", label: "ENV", description: "Set environment", icon: "globe" },
    { type: "EXPOSE", label: "EXPOSE", description: "Expose port", icon: "globe" },
    { type: "CMD", label: "CMD", description: "Default command", icon: "terminal" },
    { type: "ENTRYPOINT", label: "ENTRYPOINT", description: "Entry point", icon: "terminal" },
    { type: "VOLUME", label: "VOLUME", description: "Mount point", icon: "layers" },
    { type: "ARG", label: "ARG", description: "Build argument", icon: "key" },
    { type: "LABEL", label: "LABEL", description: "Metadata", icon: "tag" },
    { type: "USER", label: "USER", description: "Set user", icon: "user" },
    { type: "HEALTHCHECK", label: "HEALTHCHECK", description: "Health check", icon: "heart" },
  ];

  let instructions = $state<DockerfileInstruction[]>([]);
  let expandedId = $state<string | null>(null);
  let imageSearchQuery = $state("");
  let imageSearchResults = $state<{ name: string; description: string }[]>([]);
  let isSearching = $state(false);

  function generateId(): string {
    return crypto.randomUUID();
  }

  function getDefaultConfig(type: InstructionType): Record<string, any> {
    switch (type) {
      case "FROM": return { image: "", tag: "latest", alias: "" };
      case "RUN": return { commands: [""], shell: true };
      case "COPY": return { source: ".", destination: ".", from: "" };
      case "ADD": return { source: "", destination: "" };
      case "WORKDIR": return { path: "/app" };
      case "ENV": return { pairs: [{ key: "", value: "" }] };
      case "EXPOSE": return { port: "80", protocol: "tcp" };
      case "CMD": return { command: "", execForm: false, args: [""] };
      case "ENTRYPOINT": return { command: "", execForm: false, args: [""] };
      case "VOLUME": return { path: "/data" };
      case "ARG": return { name: "", defaultValue: "" };
      case "LABEL": return { pairs: [{ key: "", value: "" }] };
      case "USER": return { username: "" };
      case "HEALTHCHECK": return { test: "curl -f http://localhost/ || exit 1", interval: "30s", timeout: "10s", retries: "3", startPeriod: "0s" };
      default: return {};
    }
  }

  function addInstruction(type: InstructionType) {
    const id = generateId();
    instructions = [...instructions, { id, type, config: getDefaultConfig(type) }];
    expandedId = id;
  }

  function removeInstruction(id: string) {
    instructions = instructions.filter(i => i.id !== id);
    if (expandedId === id) expandedId = null;
  }

  function duplicateInstruction(id: string) {
    const idx = instructions.findIndex(i => i.id === id);
    if (idx === -1) return;
    const original = instructions[idx];
    const newId = generateId();
    const clone: DockerfileInstruction = {
      id: newId,
      type: original.type,
      config: JSON.parse(JSON.stringify(original.config)),
    };
    const newInstructions = [...instructions];
    newInstructions.splice(idx + 1, 0, clone);
    instructions = newInstructions;
    expandedId = newId;
  }

  function moveInstruction(id: string, direction: "up" | "down") {
    const idx = instructions.findIndex(i => i.id === id);
    if (idx === -1) return;
    if (direction === "up" && idx === 0) return;
    if (direction === "down" && idx === instructions.length - 1) return;
    const newInstructions = [...instructions];
    const swapIdx = direction === "up" ? idx - 1 : idx + 1;
    [newInstructions[idx], newInstructions[swapIdx]] = [newInstructions[swapIdx], newInstructions[idx]];
    instructions = newInstructions;
  }

  // ENV and LABEL both take key=value pairs, same helpers work for both
  function addPair(instruction: DockerfileInstruction) {
    instruction.config.pairs = [...instruction.config.pairs, { key: "", value: "" }];
    instructions = [...instructions];
  }

  function removePair(instruction: DockerfileInstruction, index: number) {
    instruction.config.pairs = instruction.config.pairs.filter((_: any, i: number) => i !== index);
    instructions = [...instructions];
  }

  function addRunCommand(instruction: DockerfileInstruction) {
    instruction.config.commands = [...instruction.config.commands, ""];
    instructions = [...instructions];
  }

  function removeRunCommand(instruction: DockerfileInstruction, index: number) {
    instruction.config.commands = instruction.config.commands.filter((_: any, i: number) => i !== index);
    instructions = [...instructions];
  }

  // exec form -> the ["a","b"] json array style
  function addExecArg(instruction: DockerfileInstruction) {
    instruction.config.args = [...instruction.config.args, ""];
    instructions = [...instructions];
  }

  function removeExecArg(instruction: DockerfileInstruction, index: number) {
    instruction.config.args = instruction.config.args.filter((_: any, i: number) => i !== index);
    instructions = [...instructions];
  }

  let searchTimeout: ReturnType<typeof setTimeout> | null = null;
  async function handleImageSearch(query: string) {
    imageSearchQuery = query;
    if (searchTimeout) clearTimeout(searchTimeout);
    if (!query.trim()) {
      imageSearchResults = [];
      return;
    }
    searchTimeout = setTimeout(async () => {
      try {
        isSearching = true;
        const results = await searchRegistry(query.trim(), 10);
        imageSearchResults = results.map(r => ({ name: r.name, description: r.description }));
      } catch {
        imageSearchResults = [];
      } finally {
        isSearching = false;
      }
    }, 400);
  }

  // turn the instruction list into actual dockerfile text
  const dockerfileText = $derived(generateDockerfile(instructions));

  function generateDockerfile(instrs: DockerfileInstruction[]): string {
    const lines: string[] = [];
    for (const instr of instrs) {
      const c = instr.config;
      switch (instr.type) {
        case "FROM": {
          let line = `FROM ${c.image || "<image>"}`;
          if (c.tag && c.tag !== "latest") line += `:${c.tag}`;
          else if (c.tag === "latest") line += `:latest`;
          if (c.alias) line += ` AS ${c.alias}`;
          lines.push(line);
          break;
        }
        case "RUN": {
          const cmds = (c.commands || []).filter((cmd: string) => cmd.trim());
          if (cmds.length === 0) {
            lines.push("RUN <command>");
          } else if (cmds.length === 1) {
            lines.push(`RUN ${cmds[0]}`);
          } else {
            lines.push(`RUN ${cmds.join(" && \\\n    ")}`);
          }
          break;
        }
        case "COPY": {
          let line = "COPY";
          if (c.from) line += ` --from=${c.from}`;
          line += ` ${c.source || "."} ${c.destination || "."}`;
          lines.push(line);
          break;
        }
        case "ADD": {
          lines.push(`ADD ${c.source || "<src>"} ${c.destination || "<dest>"}`);
          break;
        }
        case "WORKDIR": {
          lines.push(`WORKDIR ${c.path || "/app"}`);
          break;
        }
        case "ENV": {
          const pairs = (c.pairs || []).filter((p: any) => p.key.trim());
          if (pairs.length === 0) {
            lines.push("ENV <key>=<value>");
          } else {
            for (const p of pairs) {
              lines.push(`ENV ${p.key}=${p.value}`);
            }
          }
          break;
        }
        case "EXPOSE": {
          const proto = c.protocol === "udp" ? "/udp" : "";
          lines.push(`EXPOSE ${c.port || "80"}${proto}`);
          break;
        }
        case "CMD": {
          if (c.execForm) {
            const args = (c.args || []).filter((a: string) => a.trim());
            if (args.length === 0) {
              lines.push('CMD ["<command>"]');
            } else {
              lines.push(`CMD [${args.map((a: string) => `"${a}"`).join(", ")}]`);
            }
          } else {
            lines.push(`CMD ${c.command || "<command>"}`);
          }
          break;
        }
        case "ENTRYPOINT": {
          if (c.execForm) {
            const args = (c.args || []).filter((a: string) => a.trim());
            if (args.length === 0) {
              lines.push('ENTRYPOINT ["<command>"]');
            } else {
              lines.push(`ENTRYPOINT [${args.map((a: string) => `"${a}"`).join(", ")}]`);
            }
          } else {
            lines.push(`ENTRYPOINT ${c.command || "<command>"}`);
          }
          break;
        }
        case "VOLUME": {
          lines.push(`VOLUME ["${c.path || "/data"}"]`);
          break;
        }
        case "ARG": {
          let line = `ARG ${c.name || "<name>"}`;
          if (c.defaultValue) line += `=${c.defaultValue}`;
          lines.push(line);
          break;
        }
        case "LABEL": {
          const pairs = (c.pairs || []).filter((p: any) => p.key.trim());
          if (pairs.length === 0) {
            lines.push('LABEL <key>="<value>"');
          } else {
            for (const p of pairs) {
              lines.push(`LABEL ${p.key}="${p.value}"`);
            }
          }
          break;
        }
        case "USER": {
          lines.push(`USER ${c.username || "<user>"}`);
          break;
        }
        case "HEALTHCHECK": {
          let line = "HEALTHCHECK";
          const opts: string[] = [];
          if (c.interval) opts.push(`--interval=${c.interval}`);
          if (c.timeout) opts.push(`--timeout=${c.timeout}`);
          if (c.retries) opts.push(`--retries=${c.retries}`);
          if (c.startPeriod && c.startPeriod !== "0s") opts.push(`--start-period=${c.startPeriod}`);
          if (opts.length) line += ` ${opts.join(" ")}`;
          line += ` CMD ${c.test || "exit 0"}`;
          lines.push(line);
          break;
        }
      }
    }
    return lines.join("\n");
  }

  function getInstructionSummary(instr: DockerfileInstruction): string {
    const c = instr.config;
    switch (instr.type) {
      case "FROM": return `${c.image || "?"}:${c.tag || "latest"}${c.alias ? ` AS ${c.alias}` : ""}`;
      case "RUN": {
        const cmds = (c.commands || []).filter((s: string) => s.trim());
        return cmds.length ? cmds[0].substring(0, 50) + (cmds.length > 1 ? ` (+${cmds.length - 1} more)` : "") : "...";
      }
      case "COPY": return `${c.source || "."} -> ${c.destination || "."}`;
      case "ADD": return `${c.source || "?"} -> ${c.destination || "?"}`;
      case "WORKDIR": return c.path || "/app";
      case "ENV": {
        const pairs = (c.pairs || []).filter((p: any) => p.key);
        return pairs.length ? pairs.map((p: any) => `${p.key}=${p.value}`).join(", ").substring(0, 50) : "...";
      }
      case "EXPOSE": return `${c.port || "80"}${c.protocol === "udp" ? "/udp" : "/tcp"}`;
      case "CMD":
      case "ENTRYPOINT":
        return c.execForm ? (c.args || []).join(" ") || "..." : (c.command || "...");
      case "VOLUME": return c.path || "/data";
      case "ARG": return `${c.name || "?"}${c.defaultValue ? `=${c.defaultValue}` : ""}`;
      case "LABEL": {
        const pairs = (c.pairs || []).filter((p: any) => p.key);
        return pairs.length ? pairs[0].key + "=..." : "...";
      }
      case "USER": return c.username || "?";
      case "HEALTHCHECK": return c.test ? c.test.substring(0, 40) : "...";
      default: return "";
    }
  }

  function getTypeColor(type: InstructionType): string {
    const colors: Record<InstructionType, string> = {
      FROM: "bg-blue-500/15 text-blue-400 border-blue-500/30",
      RUN: "bg-green-500/15 text-green-400 border-green-500/30",
      COPY: "bg-yellow-500/15 text-yellow-400 border-yellow-500/30",
      ADD: "bg-yellow-500/15 text-yellow-400 border-yellow-500/30",
      WORKDIR: "bg-purple-500/15 text-purple-400 border-purple-500/30",
      ENV: "bg-orange-500/15 text-orange-400 border-orange-500/30",
      EXPOSE: "bg-cyan-500/15 text-cyan-400 border-cyan-500/30",
      CMD: "bg-red-500/15 text-red-400 border-red-500/30",
      ENTRYPOINT: "bg-red-500/15 text-red-400 border-red-500/30",
      VOLUME: "bg-indigo-500/15 text-indigo-400 border-indigo-500/30",
      ARG: "bg-pink-500/15 text-pink-400 border-pink-500/30",
      LABEL: "bg-teal-500/15 text-teal-400 border-teal-500/30",
      USER: "bg-emerald-500/15 text-emerald-400 border-emerald-500/30",
      HEALTHCHECK: "bg-rose-500/15 text-rose-400 border-rose-500/30",
    };
    return colors[type] || "";
  }

  async function copyDockerfile() {
    try {
      await navigator.clipboard.writeText(dockerfileText);
      toast.success("Dockerfile copied to clipboard");
    } catch {
      toast.error("Failed to copy");
    }
  }

  function downloadDockerfile() {
    const blob = new Blob([dockerfileText], { type: "text/plain" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "Dockerfile";
    a.click();
    URL.revokeObjectURL(url);
    toast.success("Dockerfile downloaded");
  }

  function clearAll() {
    instructions = [];
    expandedId = null;
  }

  function loadTemplate(name: string) {
    if (name === "node") {
      instructions = [
        { id: generateId(), type: "FROM", config: { image: "node", tag: "20-alpine", alias: "" } },
        { id: generateId(), type: "WORKDIR", config: { path: "/app" } },
        { id: generateId(), type: "COPY", config: { source: "package*.json", destination: "./", from: "" } },
        { id: generateId(), type: "RUN", config: { commands: ["npm ci --only=production"], shell: true } },
        { id: generateId(), type: "COPY", config: { source: ".", destination: ".", from: "" } },
        { id: generateId(), type: "EXPOSE", config: { port: "3000", protocol: "tcp" } },
        { id: generateId(), type: "CMD", config: { command: "", execForm: true, args: ["node", "server.js"] } },
      ];
    } else if (name === "python") {
      instructions = [
        { id: generateId(), type: "FROM", config: { image: "python", tag: "3.12-slim", alias: "" } },
        { id: generateId(), type: "WORKDIR", config: { path: "/app" } },
        { id: generateId(), type: "COPY", config: { source: "requirements.txt", destination: "./", from: "" } },
        { id: generateId(), type: "RUN", config: { commands: ["pip install --no-cache-dir -r requirements.txt"], shell: true } },
        { id: generateId(), type: "COPY", config: { source: ".", destination: ".", from: "" } },
        { id: generateId(), type: "EXPOSE", config: { port: "8000", protocol: "tcp" } },
        { id: generateId(), type: "CMD", config: { command: "", execForm: true, args: ["python", "app.py"] } },
      ];
    } else if (name === "go") {
      instructions = [
        { id: generateId(), type: "FROM", config: { image: "golang", tag: "1.22-alpine", alias: "builder" } },
        { id: generateId(), type: "WORKDIR", config: { path: "/app" } },
        { id: generateId(), type: "COPY", config: { source: "go.mod", destination: "go.sum", from: "" } },
        { id: generateId(), type: "RUN", config: { commands: ["go mod download"], shell: true } },
        { id: generateId(), type: "COPY", config: { source: ".", destination: ".", from: "" } },
        { id: generateId(), type: "RUN", config: { commands: ["CGO_ENABLED=0 go build -o /app/main ."], shell: true } },
        { id: generateId(), type: "FROM", config: { image: "alpine", tag: "3.19", alias: "" } },
        { id: generateId(), type: "COPY", config: { source: "/app/main", destination: "/main", from: "builder" } },
        { id: generateId(), type: "EXPOSE", config: { port: "8080", protocol: "tcp" } },
        { id: generateId(), type: "ENTRYPOINT", config: { command: "", execForm: true, args: ["/main"] } },
      ];
    }
    expandedId = null;
  }
</script>

<Dialog.Root bind:open onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-[95vw] w-[95vw] h-[90vh] max-h-[90vh] flex flex-col p-0">
    <Dialog.Header class="px-6 pt-6 pb-2">
      <Dialog.Title class="flex items-center gap-2">
        <FileText class="h-5 w-5" />
        Dockerfile Builder
      </Dialog.Title>
      <Dialog.Description>
        Build a Dockerfile visually by adding and configuring instructions.
      </Dialog.Description>
    </Dialog.Header>

    <div class="flex flex-1 min-h-0 border-t">
      <div class="w-56 border-r flex flex-col">
        <div class="p-3 border-b">
          <p class="text-xs font-medium text-muted-foreground uppercase tracking-wider mb-2">Instructions</p>
        </div>
        <ScrollArea class="flex-1">
          <div class="p-2 space-y-1">
            {#each instructionPalette as item}
              <button
                class="w-full text-left px-3 py-2 rounded-md text-sm hover:bg-accent transition-colors flex items-center gap-2 group"
                onclick={() => addInstruction(item.type)}
              >
                <Badge variant="outline" class="text-[10px] px-1.5 py-0 font-mono {getTypeColor(item.type)}">
                  {item.type}
                </Badge>
                <span class="text-xs text-muted-foreground group-hover:text-foreground transition-colors truncate">{item.description}</span>
              </button>
            {/each}
          </div>
          <Separator class="my-2" />
          <div class="p-2 space-y-1">
            <p class="text-xs font-medium text-muted-foreground uppercase tracking-wider px-3 mb-2">Templates</p>
            <button class="w-full text-left px-3 py-1.5 rounded-md text-xs hover:bg-accent transition-colors" onclick={() => loadTemplate("node")}>
              Node.js App
            </button>
            <button class="w-full text-left px-3 py-1.5 rounded-md text-xs hover:bg-accent transition-colors" onclick={() => loadTemplate("python")}>
              Python App
            </button>
            <button class="w-full text-left px-3 py-1.5 rounded-md text-xs hover:bg-accent transition-colors" onclick={() => loadTemplate("go")}>
              Go Multi-stage
            </button>
          </div>
          <Separator class="my-2" />
          <div class="p-2">
            <Button variant="ghost" size="sm" class="w-full text-xs text-destructive" onclick={clearAll}>
              <Trash2 class="h-3 w-3 mr-1" />
              Clear All
            </Button>
          </div>
        </ScrollArea>
      </div>

      <div class="flex-1 flex flex-col min-w-0">
        <div class="p-3 border-b flex items-center justify-between">
          <p class="text-sm font-medium">Instructions ({instructions.length})</p>
        </div>
        <ScrollArea class="flex-1">
          <div class="p-4 space-y-2">
            {#if instructions.length === 0}
              <div class="flex flex-col items-center justify-center py-20 text-muted-foreground">
                <FileText class="h-12 w-12 mb-4 opacity-30" />
                <p class="text-sm">No instructions yet</p>
                <p class="text-xs mt-1">Click an instruction from the palette to add it</p>
              </div>
            {/if}

            {#each instructions as instruction, idx (instruction.id)}
              <Card.Root class="border {expandedId === instruction.id ? 'ring-1 ring-primary/50' : ''}">
                <button
                  class="w-full text-left px-4 py-2.5 flex items-center gap-2 hover:bg-accent/50 transition-colors"
                  onclick={() => expandedId = expandedId === instruction.id ? null : instruction.id}
                >
                  <span class="text-muted-foreground text-xs font-mono w-5 text-right">{idx + 1}</span>
                  <Badge variant="outline" class="text-[10px] px-1.5 py-0 font-mono shrink-0 {getTypeColor(instruction.type)}">
                    {instruction.type}
                  </Badge>
                  <span class="text-xs text-muted-foreground truncate flex-1">{getInstructionSummary(instruction)}</span>
                  <div class="flex items-center gap-0.5 shrink-0">
                    <Button variant="ghost" size="icon" class="h-6 w-6" onclick={(e: MouseEvent) => { e.stopPropagation(); moveInstruction(instruction.id, "up"); }} disabled={idx === 0}>
                      <ChevronUp class="h-3 w-3" />
                    </Button>
                    <Button variant="ghost" size="icon" class="h-6 w-6" onclick={(e: MouseEvent) => { e.stopPropagation(); moveInstruction(instruction.id, "down"); }} disabled={idx === instructions.length - 1}>
                      <ChevronDown class="h-3 w-3" />
                    </Button>
                    <Button variant="ghost" size="icon" class="h-6 w-6" onclick={(e: MouseEvent) => { e.stopPropagation(); duplicateInstruction(instruction.id); }}>
                      <Copy class="h-3 w-3" />
                    </Button>
                    <Button variant="ghost" size="icon" class="h-6 w-6 text-destructive" onclick={(e: MouseEvent) => { e.stopPropagation(); removeInstruction(instruction.id); }}>
                      <Trash2 class="h-3 w-3" />
                    </Button>
                  </div>
                </button>

                {#if expandedId === instruction.id}
                  <div class="px-4 pb-4 pt-2 border-t space-y-3">
                    {#if instruction.type === "FROM"}
                      <div class="space-y-2">
                        <Label class="text-xs">Image Name</Label>
                        <div class="relative">
                          <Input
                            class="text-sm"
                            placeholder="e.g. node, python, ubuntu"
                            bind:value={instruction.config.image}
                            oninput={(e: Event) => handleImageSearch((e.target as HTMLInputElement).value)}
                          />
                          {#if imageSearchResults.length > 0 && imageSearchQuery && instruction.config.image === imageSearchQuery}
                            <div class="absolute z-10 top-full mt-1 left-0 right-0 bg-popover border rounded-md shadow-lg max-h-40 overflow-auto">
                              {#each imageSearchResults as result}
                                <button
                                  class="w-full text-left px-3 py-2 text-sm hover:bg-accent flex items-center gap-2"
                                  onclick={() => { instruction.config.image = result.name; imageSearchResults = []; instructions = [...instructions]; }}
                                >
                                  <span class="font-mono text-xs">{result.name}</span>
                                  <span class="text-xs text-muted-foreground truncate">{result.description}</span>
                                </button>
                              {/each}
                            </div>
                          {/if}
                        </div>
                      </div>
                      <div class="grid grid-cols-2 gap-2">
                        <div class="space-y-1">
                          <Label class="text-xs">Tag</Label>
                          <Input class="text-sm" placeholder="latest" bind:value={instruction.config.tag} oninput={() => instructions = [...instructions]} />
                        </div>
                        <div class="space-y-1">
                          <Label class="text-xs">Alias (AS)</Label>
                          <Input class="text-sm" placeholder="builder" bind:value={instruction.config.alias} oninput={() => instructions = [...instructions]} />
                        </div>
                      </div>

                    {:else if instruction.type === "RUN"}
                      <div class="space-y-2">
                        <div class="flex items-center justify-between">
                          <Label class="text-xs">Commands (joined with &&)</Label>
                          <Button variant="ghost" size="sm" class="h-6 text-xs" onclick={() => addRunCommand(instruction)}>
                            <Plus class="h-3 w-3 mr-1" /> Add
                          </Button>
                        </div>
                        {#each instruction.config.commands as cmd, cmdIdx}
                          <div class="flex items-center gap-2">
                            <Input
                              class="text-sm font-mono flex-1"
                              placeholder="apt-get update"
                              bind:value={instruction.config.commands[cmdIdx]}
                              oninput={() => instructions = [...instructions]}
                            />
                            {#if instruction.config.commands.length > 1}
                              <Button variant="ghost" size="icon" class="h-7 w-7 text-destructive shrink-0" onclick={() => removeRunCommand(instruction, cmdIdx)}>
                                <Trash2 class="h-3 w-3" />
                              </Button>
                            {/if}
                          </div>
                        {/each}
                      </div>

                    {:else if instruction.type === "COPY" || instruction.type === "ADD"}
                      <div class="grid grid-cols-2 gap-2">
                        <div class="space-y-1">
                          <Label class="text-xs">Source</Label>
                          <Input class="text-sm font-mono" placeholder="." bind:value={instruction.config.source} oninput={() => instructions = [...instructions]} />
                        </div>
                        <div class="space-y-1">
                          <Label class="text-xs">Destination</Label>
                          <Input class="text-sm font-mono" placeholder="./" bind:value={instruction.config.destination} oninput={() => instructions = [...instructions]} />
                        </div>
                      </div>
                      {#if instruction.type === "COPY"}
                        <div class="space-y-1">
                          <Label class="text-xs">From stage (optional)</Label>
                          <Input class="text-sm font-mono" placeholder="builder" bind:value={instruction.config.from} oninput={() => instructions = [...instructions]} />
                        </div>
                      {/if}

                    {:else if instruction.type === "WORKDIR"}
                      <div class="space-y-1">
                        <Label class="text-xs">Working Directory</Label>
                        <Input class="text-sm font-mono" placeholder="/app" bind:value={instruction.config.path} oninput={() => instructions = [...instructions]} />
                      </div>

                    {:else if instruction.type === "ENV" || instruction.type === "LABEL"}
                      <div class="space-y-2">
                        <div class="flex items-center justify-between">
                          <Label class="text-xs">Key-Value Pairs</Label>
                          <Button variant="ghost" size="sm" class="h-6 text-xs" onclick={() => addPair(instruction)}>
                            <Plus class="h-3 w-3 mr-1" /> Add
                          </Button>
                        </div>
                        {#each instruction.config.pairs as pair, pairIdx}
                          <div class="flex items-center gap-2">
                            <Input
                              class="text-sm font-mono flex-1"
                              placeholder="KEY"
                              bind:value={instruction.config.pairs[pairIdx].key}
                              oninput={() => instructions = [...instructions]}
                            />
                            <span class="text-muted-foreground text-xs">=</span>
                            <Input
                              class="text-sm font-mono flex-1"
                              placeholder="value"
                              bind:value={instruction.config.pairs[pairIdx].value}
                              oninput={() => instructions = [...instructions]}
                            />
                            {#if instruction.config.pairs.length > 1}
                              <Button variant="ghost" size="icon" class="h-7 w-7 text-destructive shrink-0" onclick={() => removePair(instruction, pairIdx)}>
                                <Trash2 class="h-3 w-3" />
                              </Button>
                            {/if}
                          </div>
                        {/each}
                      </div>

                    {:else if instruction.type === "EXPOSE"}
                      <div class="grid grid-cols-2 gap-2">
                        <div class="space-y-1">
                          <Label class="text-xs">Port</Label>
                          <Input class="text-sm font-mono" type="number" placeholder="80" bind:value={instruction.config.port} oninput={() => instructions = [...instructions]} />
                        </div>
                        <div class="space-y-1">
                          <Label class="text-xs">Protocol</Label>
                          <div class="flex items-center gap-2 mt-1">
                            <button
                              class="px-3 py-1.5 rounded text-xs font-medium transition-colors {instruction.config.protocol === 'tcp' ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground hover:bg-accent'}"
                              onclick={() => { instruction.config.protocol = 'tcp'; instructions = [...instructions]; }}
                            >TCP</button>
                            <button
                              class="px-3 py-1.5 rounded text-xs font-medium transition-colors {instruction.config.protocol === 'udp' ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground hover:bg-accent'}"
                              onclick={() => { instruction.config.protocol = 'udp'; instructions = [...instructions]; }}
                            >UDP</button>
                          </div>
                        </div>
                      </div>

                    {:else if instruction.type === "CMD" || instruction.type === "ENTRYPOINT"}
                      <div class="space-y-3">
                        <div class="flex items-center gap-3">
                          <Label class="text-xs">Form:</Label>
                          <button
                            class="px-3 py-1 rounded text-xs font-medium transition-colors {!instruction.config.execForm ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground hover:bg-accent'}"
                            onclick={() => { instruction.config.execForm = false; instructions = [...instructions]; }}
                          >Shell</button>
                          <button
                            class="px-3 py-1 rounded text-xs font-medium transition-colors {instruction.config.execForm ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground hover:bg-accent'}"
                            onclick={() => { instruction.config.execForm = true; instructions = [...instructions]; }}
                          >Exec (JSON)</button>
                        </div>
                        {#if instruction.config.execForm}
                          <div class="space-y-2">
                            <div class="flex items-center justify-between">
                              <Label class="text-xs">Arguments</Label>
                              <Button variant="ghost" size="sm" class="h-6 text-xs" onclick={() => addExecArg(instruction)}>
                                <Plus class="h-3 w-3 mr-1" /> Add
                              </Button>
                            </div>
                            {#each instruction.config.args as arg, argIdx}
                              <div class="flex items-center gap-2">
                                <Badge variant="outline" class="text-[10px] shrink-0">[{argIdx}]</Badge>
                                <Input
                                  class="text-sm font-mono flex-1"
                                  placeholder={argIdx === 0 ? "command" : "arg"}
                                  bind:value={instruction.config.args[argIdx]}
                                  oninput={() => instructions = [...instructions]}
                                />
                                {#if instruction.config.args.length > 1}
                                  <Button variant="ghost" size="icon" class="h-7 w-7 text-destructive shrink-0" onclick={() => removeExecArg(instruction, argIdx)}>
                                    <Trash2 class="h-3 w-3" />
                                  </Button>
                                {/if}
                              </div>
                            {/each}
                          </div>
                        {:else}
                          <div class="space-y-1">
                            <Label class="text-xs">Command</Label>
                            <Input class="text-sm font-mono" placeholder="node server.js" bind:value={instruction.config.command} oninput={() => instructions = [...instructions]} />
                          </div>
                        {/if}
                      </div>

                    {:else if instruction.type === "VOLUME"}
                      <div class="space-y-1">
                        <Label class="text-xs">Mount Point</Label>
                        <Input class="text-sm font-mono" placeholder="/data" bind:value={instruction.config.path} oninput={() => instructions = [...instructions]} />
                      </div>

                    {:else if instruction.type === "ARG"}
                      <div class="grid grid-cols-2 gap-2">
                        <div class="space-y-1">
                          <Label class="text-xs">Argument Name</Label>
                          <Input class="text-sm font-mono" placeholder="VERSION" bind:value={instruction.config.name} oninput={() => instructions = [...instructions]} />
                        </div>
                        <div class="space-y-1">
                          <Label class="text-xs">Default Value</Label>
                          <Input class="text-sm font-mono" placeholder="(optional)" bind:value={instruction.config.defaultValue} oninput={() => instructions = [...instructions]} />
                        </div>
                      </div>

                    {:else if instruction.type === "USER"}
                      <div class="space-y-1">
                        <Label class="text-xs">Username</Label>
                        <Input class="text-sm font-mono" placeholder="node" bind:value={instruction.config.username} oninput={() => instructions = [...instructions]} />
                      </div>

                    {:else if instruction.type === "HEALTHCHECK"}
                      <div class="space-y-3">
                        <div class="space-y-1">
                          <Label class="text-xs">Test Command</Label>
                          <Input class="text-sm font-mono" placeholder="curl -f http://localhost/ || exit 1" bind:value={instruction.config.test} oninput={() => instructions = [...instructions]} />
                        </div>
                        <div class="grid grid-cols-4 gap-2">
                          <div class="space-y-1">
                            <Label class="text-xs">Interval</Label>
                            <Input class="text-sm font-mono" placeholder="30s" bind:value={instruction.config.interval} oninput={() => instructions = [...instructions]} />
                          </div>
                          <div class="space-y-1">
                            <Label class="text-xs">Timeout</Label>
                            <Input class="text-sm font-mono" placeholder="10s" bind:value={instruction.config.timeout} oninput={() => instructions = [...instructions]} />
                          </div>
                          <div class="space-y-1">
                            <Label class="text-xs">Retries</Label>
                            <Input class="text-sm font-mono" placeholder="3" bind:value={instruction.config.retries} oninput={() => instructions = [...instructions]} />
                          </div>
                          <div class="space-y-1">
                            <Label class="text-xs">Start Period</Label>
                            <Input class="text-sm font-mono" placeholder="0s" bind:value={instruction.config.startPeriod} oninput={() => instructions = [...instructions]} />
                          </div>
                        </div>
                      </div>
                    {/if}
                  </div>
                {/if}
              </Card.Root>
            {/each}
          </div>
        </ScrollArea>
      </div>

      <div class="w-[380px] border-l flex flex-col">
        <div class="p-3 border-b flex items-center justify-between">
          <p class="text-sm font-medium">Dockerfile Preview</p>
          <div class="flex items-center gap-1">
            <Button variant="ghost" size="icon" class="h-7 w-7" onclick={copyDockerfile} disabled={!dockerfileText}>
              <Copy class="h-3.5 w-3.5" />
            </Button>
            <Button variant="ghost" size="icon" class="h-7 w-7" onclick={downloadDockerfile} disabled={!dockerfileText}>
              <Download class="h-3.5 w-3.5" />
            </Button>
          </div>
        </div>
        <ScrollArea class="flex-1">
          <pre class="p-4 text-xs font-mono leading-relaxed whitespace-pre-wrap break-all">{#if dockerfileText}{#each dockerfileText.split('\n') as line, lineIdx}<span class="text-muted-foreground select-none">{String(lineIdx + 1).padStart(2, ' ')}  </span>{#if line.startsWith('FROM')}<span class="text-blue-400">{line}</span>{:else if line.startsWith('RUN')}<span class="text-green-400">{line}</span>{:else if line.startsWith('COPY') || line.startsWith('ADD')}<span class="text-yellow-400">{line}</span>{:else if line.startsWith('WORKDIR')}<span class="text-purple-400">{line}</span>{:else if line.startsWith('ENV')}<span class="text-orange-400">{line}</span>{:else if line.startsWith('EXPOSE')}<span class="text-cyan-400">{line}</span>{:else if line.startsWith('CMD') || line.startsWith('ENTRYPOINT')}<span class="text-red-400">{line}</span>{:else if line.startsWith('VOLUME')}<span class="text-indigo-400">{line}</span>{:else if line.startsWith('ARG')}<span class="text-pink-400">{line}</span>{:else if line.startsWith('LABEL')}<span class="text-teal-400">{line}</span>{:else if line.startsWith('USER')}<span class="text-emerald-400">{line}</span>{:else if line.startsWith('HEALTHCHECK')}<span class="text-rose-400">{line}</span>{:else}{line}{/if}
{/each}{:else}<span class="text-muted-foreground italic">Empty Dockerfile</span>{/if}</pre>
        </ScrollArea>
        <div class="p-3 border-t space-y-2">
          <Button class="w-full" disabled={instructions.length === 0} onclick={async () => { await copyDockerfile(); toast.success("Dockerfile copied! Use Build Image dialog to build."); }}>
            <Hammer class="h-4 w-4 mr-2" />
            Copy & Build Image
          </Button>
        </div>
      </div>
    </div>
  </Dialog.Content>
</Dialog.Root>
