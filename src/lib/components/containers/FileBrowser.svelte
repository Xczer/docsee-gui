<script lang="ts">
  import {
    FolderOpen, File, ArrowUp, RefreshCw, Home, FileText,
    AlertCircle, ChevronRight, Folder
  } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Card from "$lib/components/ui/card";
  import * as Sheet from "$lib/components/ui/sheet";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import * as Alert from "$lib/components/ui/alert";
  import { Skeleton } from "$lib/components/ui/skeleton";
  import * as Table from "$lib/components/ui/table";
  import { Separator } from "$lib/components/ui/separator";
  import { invoke } from "@tauri-apps/api/core";
  import { toast } from "svelte-sonner";

  interface Props {
    containerId: string;
    containerName: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { containerId, containerName, open, onOpenChange }: Props = $props();

  interface FileEntry {
    name: string;
    permissions: string;
    owner: string;
    size: string;
    date: string;
    isDirectory: boolean;
    isSymlink: boolean;
    linkTarget: string;
  }

  let currentPath = $state("/");
  let entries = $state<FileEntry[]>([]);
  let isLoading = $state(false);
  let error = $state<string | null>(null);
  let fileContent = $state<string | null>(null);
  let viewingFile = $state<string | null>(null);
  let isLoadingFile = $state(false);

  const pathParts = $derived(() => {
    const parts = currentPath.split("/").filter(Boolean);
    return parts;
  });

  function parseLsOutput(output: string): FileEntry[] {
    const lines = output.split("\n").filter(l => l.trim());
    const result: FileEntry[] = [];

    for (const line of lines) {
      if (line.startsWith("total ")) continue;

      // groups: perms, owner, size, date(3 fields), name (with optional -> target)
      const match = line.match(/^([drwxlsStT\-]+)\s+\d+\s+(\S+)\s+\S+\s+(\S+)\s+(\S+\s+\S+\s+\S+)\s+(.+)$/);
      if (!match) continue;

      const [, permissions, owner, size, date, nameAndLink] = match;
      const name = nameAndLink.split(" -> ")[0];
      const linkTarget = nameAndLink.includes(" -> ") ? nameAndLink.split(" -> ")[1] : "";

      if (name === "." || name === "..") continue;

      result.push({
        name,
        permissions,
        owner,
        size,
        date: date.trim(),
        isDirectory: permissions.startsWith("d"),
        isSymlink: permissions.startsWith("l"),
        linkTarget,
      });
    }

    // folders on top, then a-z
    result.sort((a, b) => {
      if (a.isDirectory && !b.isDirectory) return -1;
      if (!a.isDirectory && b.isDirectory) return 1;
      return a.name.localeCompare(b.name);
    });

    return result;
  }

  async function listDirectory(path: string) {
    try {
      isLoading = true;
      error = null;
      fileContent = null;
      viewingFile = null;

      const output: string = await invoke("exec_container_cmd", {
        id: containerId,
        cmd: ["ls", "-la", "--color=never", path],
        interactive: false,
        tty: false,
      });

      entries = parseLsOutput(output);
      currentPath = path;
    } catch (err: any) {
      console.error("Failed to list directory:", err);
      error = err.message || err || "Failed to list directory";
      entries = [];
    } finally {
      isLoading = false;
    }
  }

  function navigateToDirectory(name: string) {
    const newPath = currentPath === "/" ? `/${name}` : `${currentPath}/${name}`;
    listDirectory(newPath);
  }

  function navigateUp() {
    if (currentPath === "/") return;
    const parts = currentPath.split("/").filter(Boolean);
    parts.pop();
    const newPath = "/" + parts.join("/");
    listDirectory(newPath);
  }

  function navigateToBreadcrumb(index: number) {
    const parts = pathParts();
    const newPath = "/" + parts.slice(0, index + 1).join("/");
    listDirectory(newPath);
  }

  async function viewFile(name: string) {
    try {
      isLoadingFile = true;
      error = null;

      const filePath = currentPath === "/" ? `/${name}` : `${currentPath}/${name}`;
      const output: string = await invoke("exec_container_cmd", {
        id: containerId,
        cmd: ["head", "-c", "102400", filePath],
        interactive: false,
        tty: false,
      });

      fileContent = output;
      viewingFile = name;
    } catch (err: any) {
      console.error("Failed to read file:", err);
      toast.error(`Failed to read file: ${err.message || err}`);
    } finally {
      isLoadingFile = false;
    }
  }

  function closeFileView() {
    fileContent = null;
    viewingFile = null;
  }

  function formatSize(size: string): string {
    const num = parseInt(size);
    if (isNaN(num)) return size;
    if (num < 1024) return `${num} B`;
    if (num < 1024 * 1024) return `${(num / 1024).toFixed(1)} KB`;
    if (num < 1024 * 1024 * 1024) return `${(num / 1024 / 1024).toFixed(1)} MB`;
    return `${(num / 1024 / 1024 / 1024).toFixed(1)} GB`;
  }

  // reset to / every time sheet opens
  $effect(() => {
    if (open && containerId) {
      currentPath = "/";
      listDirectory("/");
    }
  });
</script>

<Sheet.Root {open} {onOpenChange}>
  <Sheet.Content side="right" class="w-full sm:max-w-4xl flex flex-col">
    <Sheet.Header class="space-y-4 flex-shrink-0">
      <div class="flex items-center justify-between">
        <div class="space-y-1">
          <Sheet.Title class="flex items-center gap-2">
            <FolderOpen class="h-5 w-5" />
            File Browser
          </Sheet.Title>
          <Sheet.Description>
            Browsing files in <span class="font-mono font-medium">{containerName}</span>
          </Sheet.Description>
        </div>

        <div class="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onclick={() => listDirectory(currentPath)}
            disabled={isLoading}
          >
            <RefreshCw class="mr-2 h-4 w-4 {isLoading ? 'animate-spin' : ''}" />
            Refresh
          </Button>
        </div>
      </div>

      <!-- Breadcrumb Navigation -->
      <Card.Root>
        <Card.Content class="p-3">
          <div class="flex items-center gap-1 flex-wrap">
            <Button
              variant="ghost"
              size="sm"
              class="h-7 px-2"
              onclick={() => listDirectory("/")}
            >
              <Home class="h-3 w-3" />
            </Button>
            {#each pathParts() as part, index}
              <ChevronRight class="h-3 w-3 text-muted-foreground shrink-0" />
              <Button
                variant="ghost"
                size="sm"
                class="h-7 px-2 font-mono text-xs"
                onclick={() => navigateToBreadcrumb(index)}
              >
                {part}
              </Button>
            {/each}
          </div>
        </Card.Content>
      </Card.Root>
    </Sheet.Header>

    <!-- Error Display -->
    {#if error}
      <Alert.Root variant="destructive" class="my-4 flex-shrink-0">
        <AlertCircle class="h-4 w-4" />
        <Alert.Title>Error</Alert.Title>
        <Alert.Description>{error}</Alert.Description>
      </Alert.Root>
    {/if}

    <!-- Content -->
    <div class="flex-1 mt-4 min-h-0">
      {#if viewingFile && fileContent !== null}
        <!-- File Viewer -->
        <Card.Root class="h-full flex flex-col">
          <Card.Header class="pb-3 flex-shrink-0">
            <div class="flex items-center justify-between">
              <Card.Title class="flex items-center gap-2 text-base">
                <FileText class="h-4 w-4" />
                {viewingFile}
              </Card.Title>
              <Button variant="outline" size="sm" onclick={closeFileView}>
                Back to Files
              </Button>
            </div>
          </Card.Header>
          <Card.Content class="p-0 flex-1 min-h-0">
            <ScrollArea class="h-full">
              <pre class="p-4 text-sm font-mono whitespace-pre-wrap break-all">{fileContent}</pre>
            </ScrollArea>
          </Card.Content>
        </Card.Root>
      {:else}
        <!-- Directory Listing -->
        <Card.Root class="h-full flex flex-col">
          <Card.Header class="pb-3 flex-shrink-0">
            <div class="flex items-center justify-between">
              <Card.Title class="flex items-center gap-2 text-base">
                <Folder class="h-4 w-4" />
                {currentPath}
              </Card.Title>
              <div class="flex items-center gap-2">
                {#if currentPath !== "/"}
                  <Button variant="outline" size="sm" onclick={navigateUp}>
                    <ArrowUp class="mr-1 h-3 w-3" />
                    Up
                  </Button>
                {/if}
                <Badge variant="secondary">{entries.length} items</Badge>
              </div>
            </div>
          </Card.Header>

          <Card.Content class="p-0 flex-1 min-h-0">
            {#if isLoading}
              <div class="p-6 space-y-3">
                {#each Array(8) as _}
                  <div class="flex items-center space-x-3">
                    <Skeleton class="h-4 w-4 rounded" />
                    <Skeleton class="h-4 w-48 rounded" />
                    <Skeleton class="h-4 w-16 rounded" />
                    <Skeleton class="h-4 w-24 rounded" />
                  </div>
                {/each}
              </div>
            {:else if entries.length === 0}
              <div class="flex flex-col items-center justify-center h-48 text-center">
                <FolderOpen class="mb-4 h-12 w-12 text-muted-foreground/50" />
                <h3 class="mb-2 text-lg font-semibold">Empty directory</h3>
                <p class="text-sm text-muted-foreground">This directory contains no files.</p>
              </div>
            {:else}
              <ScrollArea class="h-full">
                <Table.Root>
                  <Table.Header>
                    <Table.Row>
                      <Table.Head class="min-w-[250px]">Name</Table.Head>
                      <Table.Head class="min-w-[80px]">Size</Table.Head>
                      <Table.Head class="min-w-[110px]">Permissions</Table.Head>
                      <Table.Head class="min-w-[80px]">Owner</Table.Head>
                      <Table.Head class="min-w-[130px]">Modified</Table.Head>
                    </Table.Row>
                  </Table.Header>
                  <Table.Body>
                    {#each entries as entry (entry.name)}
                      <Table.Row
                        class="hover:bg-muted/50 cursor-pointer"
                        onclick={() => {
                          if (entry.isDirectory) {
                            navigateToDirectory(entry.name);
                          } else {
                            viewFile(entry.name);
                          }
                        }}
                      >
                        <Table.Cell>
                          <div class="flex items-center gap-2">
                            {#if entry.isDirectory}
                              <Folder class="h-4 w-4 text-blue-500 shrink-0" />
                            {:else if entry.isSymlink}
                              <File class="h-4 w-4 text-purple-500 shrink-0" />
                            {:else}
                              <File class="h-4 w-4 text-muted-foreground shrink-0" />
                            {/if}
                            <span class="font-mono text-sm truncate">
                              {entry.name}
                              {#if entry.isSymlink && entry.linkTarget}
                                <span class="text-muted-foreground"> → {entry.linkTarget}</span>
                              {/if}
                            </span>
                          </div>
                        </Table.Cell>
                        <Table.Cell class="font-mono text-xs text-muted-foreground">
                          {entry.isDirectory ? "-" : formatSize(entry.size)}
                        </Table.Cell>
                        <Table.Cell class="font-mono text-xs text-muted-foreground">
                          {entry.permissions}
                        </Table.Cell>
                        <Table.Cell class="text-xs text-muted-foreground">
                          {entry.owner}
                        </Table.Cell>
                        <Table.Cell class="text-xs text-muted-foreground">
                          {entry.date}
                        </Table.Cell>
                      </Table.Row>
                    {/each}
                  </Table.Body>
                </Table.Root>
              </ScrollArea>
            {/if}
          </Card.Content>
        </Card.Root>
      {/if}
    </div>
  </Sheet.Content>
</Sheet.Root>
