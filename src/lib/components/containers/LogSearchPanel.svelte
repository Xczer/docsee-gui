<script lang="ts">
  import {
    Search,
    X,
    Download,
    Copy,
    FileText,
    FileDown,
    FileSpreadsheet,
    RegexIcon,
    CaseSensitive,
    Filter,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Separator } from "$lib/components/ui/separator";
  import * as Select from "$lib/components/ui/select";
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu";

  import type { ContainerLogLine } from "$lib/types/container";
  import { toast } from "svelte-sonner";

  interface Props {
    logs: ContainerLogLine[];
    containerName?: string;
    onFilteredLogs: (filtered: ContainerLogLine[]) => void;
  }

  const { logs, containerName = "container", onFilteredLogs }: Props = $props();

  // biome-ignore lint/style/useConst: svelte binding
  let searchTerm = $state("");
  // biome-ignore lint/style/useConst: svelte binding
  let isRegex = $state(false);
  // biome-ignore lint/style/useConst: svelte binding
  let caseSensitive = $state(false);
  // biome-ignore lint/style/useConst: svelte binding
  let streamFilter = $state<"both" | "stdout" | "stderr">("both");
  // biome-ignore lint/style/useConst: svelte binding
  let dateFrom = $state("");
  // biome-ignore lint/style/useConst: svelte binding
  let dateTo = $state("");

  let regexError = $state<string | null>(null);

  // show error live as user types the pattern
  $effect(() => {
    if (isRegex && searchTerm.trim()) {
      try {
        new RegExp(searchTerm, caseSensitive ? "" : "i");
        regexError = null;
      } catch (e: any) {
        regexError = e.message || "Invalid regular expression";
      }
    } else {
      regexError = null;
    }
  });

  const filteredLogs = $derived.by(() => {
    let result = logs;

    if (streamFilter !== "both") {
      result = result.filter((log) => log.stream === streamFilter);
    }

    if (dateFrom) {
      try {
        const fromDate = new Date(dateFrom);
        result = result.filter((log) => {
          if (!log.timestamp) return true;
          return new Date(log.timestamp) >= fromDate;
        });
      } catch {
        // invalid date, skip filter
      }
    }

    if (dateTo) {
      try {
        const toDate = new Date(dateTo);
        result = result.filter((log) => {
          if (!log.timestamp) return true;
          return new Date(log.timestamp) <= toDate;
        });
      } catch {
        // invalid date, skip filter
      }
    }

    if (searchTerm.trim()) {
      if (isRegex) {
        try {
          const regex = new RegExp(searchTerm, caseSensitive ? "g" : "gi");
          result = result.filter((log) => regex.test(log.content));
        } catch {
          // invalid regex, don't filter
        }
      } else {
        const term = caseSensitive
          ? searchTerm
          : searchTerm.toLowerCase();
        result = result.filter((log) => {
          const content = caseSensitive
            ? log.content
            : log.content.toLowerCase();
          return content.includes(term);
        });
      }
    }

    return result;
  });

  // let parent know whenever the filtered set changes
  $effect(() => {
    onFilteredLogs(filteredLogs);
  });

  const hasActiveFilters = $derived(
    searchTerm.trim() !== "" ||
      streamFilter !== "both" ||
      dateFrom !== "" ||
      dateTo !== "",
  );

  function clearFilters() {
    searchTerm = "";
    isRegex = false;
    caseSensitive = false;
    streamFilter = "both";
    dateFrom = "";
    dateTo = "";
  }

  function downloadFile(content: string, filename: string, mimeType: string) {
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  }

  function getDateSuffix(): string {
    return new Date().toISOString().split("T")[0];
  }

  async function copyAll() {
    try {
      const text = filteredLogs
        .map((log) => {
          const ts = log.timestamp ? `[${log.timestamp}] ` : "";
          return `${ts}[${log.stream}] ${log.content}`;
        })
        .join("\n");

      await navigator.clipboard.writeText(text);
      toast.success(`Copied ${filteredLogs.length} log entries`);
    } catch {
      toast.error("Failed to copy to clipboard");
    }
  }

  function downloadAsLog() {
    const text = filteredLogs
      .map((log) => {
        const ts = log.timestamp ? `[${log.timestamp}] ` : "";
        return `${ts}[${log.stream}] ${log.content}`;
      })
      .join("\n");

    downloadFile(
      text,
      `${containerName}_logs_${getDateSuffix()}.log`,
      "text/plain",
    );
    toast.success("Logs downloaded as .log file");
  }

  function downloadAsJson() {
    const data = filteredLogs.map((log) => ({
      timestamp: log.timestamp ?? null,
      stream: log.stream,
      content: log.content,
    }));

    downloadFile(
      JSON.stringify(data, null, 2),
      `${containerName}_logs_${getDateSuffix()}.json`,
      "application/json",
    );
    toast.success("Logs downloaded as JSON");
  }

  function downloadAsCsv() {
    const header = "timestamp,stream,content";
    const rows = filteredLogs.map((log) => {
      const ts = log.timestamp ? `"${log.timestamp}"` : '""';
      const stream = `"${log.stream}"`;
      // double up quotes so csv doesnt break
      const content = `"${log.content.replace(/"/g, '""')}"`;
      return `${ts},${stream},${content}`;
    });

    downloadFile(
      [header, ...rows].join("\n"),
      `${containerName}_logs_${getDateSuffix()}.csv`,
      "text/csv",
    );
    toast.success("Logs downloaded as CSV");
  }
</script>

<div class="space-y-3">
  <!-- Search Row -->
  <div class="flex flex-col sm:flex-row gap-2">
    <div class="relative flex-1">
      <Search
        class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground"
      />
      <Input
        placeholder={isRegex ? "Regex pattern..." : "Search logs..."}
        bind:value={searchTerm}
        class="pl-10 pr-20 font-mono text-sm {regexError ? 'border-destructive' : ''}"
      />
      <div
        class="absolute right-2 top-1/2 -translate-y-1/2 flex items-center gap-0.5"
      >
        <Button
          variant={isRegex ? "default" : "ghost"}
          size="icon"
          class="h-6 w-6"
          onclick={() => (isRegex = !isRegex)}
          title="Toggle regex mode"
        >
          <RegexIcon class="h-3.5 w-3.5" />
        </Button>
        <Button
          variant={caseSensitive ? "default" : "ghost"}
          size="icon"
          class="h-6 w-6"
          onclick={() => (caseSensitive = !caseSensitive)}
          title="Toggle case sensitivity"
        >
          <CaseSensitive class="h-3.5 w-3.5" />
        </Button>
      </div>
    </div>

    <!-- Stream Filter -->
    <Select.Root type="single" bind:value={streamFilter}>
      <Select.Trigger class="w-[140px]">
        <Filter class="mr-2 h-3.5 w-3.5" />
        <span
          >{streamFilter === "both"
            ? "All streams"
            : streamFilter}</span
        >
      </Select.Trigger>
      <Select.Content>
        <Select.Item value="both">All streams</Select.Item>
        <Select.Item value="stdout">stdout only</Select.Item>
        <Select.Item value="stderr">stderr only</Select.Item>
      </Select.Content>
    </Select.Root>
  </div>

  <!-- Regex error -->
  {#if regexError}
    <p class="text-xs text-destructive font-mono">{regexError}</p>
  {/if}

  <!-- Date range + Actions row -->
  <div class="flex flex-col sm:flex-row gap-2 items-end">
    <div class="flex gap-2 flex-1">
      <div class="flex-1 space-y-1">
        <Label class="text-xs text-muted-foreground">From</Label>
        <Input
          type="datetime-local"
          bind:value={dateFrom}
          class="text-sm h-8"
        />
      </div>
      <div class="flex-1 space-y-1">
        <Label class="text-xs text-muted-foreground">To</Label>
        <Input
          type="datetime-local"
          bind:value={dateTo}
          class="text-sm h-8"
        />
      </div>
    </div>

    <div class="flex items-center gap-1">
      <!-- Export -->
      <Button
        variant="outline"
        size="sm"
        onclick={copyAll}
        disabled={filteredLogs.length === 0}
        class="h-8"
      >
        <Copy class="mr-1 h-3.5 w-3.5" />
        Copy
      </Button>

      <DropdownMenu.Root>
        <DropdownMenu.Trigger>
          <Button
            variant="outline"
            size="sm"
            disabled={filteredLogs.length === 0}
            class="h-8"
          >
            <Download class="mr-1 h-3.5 w-3.5" />
            Export
          </Button>
        </DropdownMenu.Trigger>
        <DropdownMenu.Content align="end">
          <DropdownMenu.Item onclick={downloadAsLog}>
            <FileText class="mr-2 h-4 w-4" />
            Download as .log
          </DropdownMenu.Item>
          <DropdownMenu.Item onclick={downloadAsJson}>
            <FileDown class="mr-2 h-4 w-4" />
            Download as JSON
          </DropdownMenu.Item>
          <DropdownMenu.Item onclick={downloadAsCsv}>
            <FileSpreadsheet class="mr-2 h-4 w-4" />
            Download as CSV
          </DropdownMenu.Item>
        </DropdownMenu.Content>
      </DropdownMenu.Root>

      {#if hasActiveFilters}
        <Button
          variant="ghost"
          size="sm"
          onclick={clearFilters}
          class="h-8"
        >
          <X class="mr-1 h-3.5 w-3.5" />
          Clear
        </Button>
      {/if}
    </div>
  </div>

  <!-- Match count -->
  <div class="flex items-center justify-between text-xs text-muted-foreground">
    <span>
      {#if hasActiveFilters}
        <Badge variant="secondary" class="text-xs font-normal">
          {filteredLogs.length} of {logs.length} lines match
        </Badge>
      {:else}
        {logs.length} total lines
      {/if}
    </span>

    <div class="flex items-center gap-2">
      {#if isRegex}
        <Badge variant="outline" class="text-xs">Regex</Badge>
      {/if}
      {#if caseSensitive}
        <Badge variant="outline" class="text-xs">Case Sensitive</Badge>
      {/if}
      {#if streamFilter !== "both"}
        <Badge variant="outline" class="text-xs">{streamFilter}</Badge>
      {/if}
    </div>
  </div>
</div>
