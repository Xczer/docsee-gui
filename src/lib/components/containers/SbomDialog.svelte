<!-- Docker Scout SBOM — Software Bill of Materials -->
<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Badge } from "$lib/components/ui/badge";
  import * as Table from "$lib/components/ui/table";
  import * as Select from "$lib/components/ui/select";
  import { sbomImage, type SbomPackage, type SbomResult } from "$lib/services/tauri-commands";
  import { PackageSearch, RefreshCw, Download, AlertCircle, Shield } from "lucide-svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    imageRef: string;
    imageName: string;
  }

  const { open, onOpenChange, imageRef, imageName }: Props = $props();

  let result = $state<SbomResult | null>(null);
  let loading = $state(false);
  let search = $state("");
  let ecoFilter = $state("all");

  const ecosystems = $derived(() => {
    if (!result) return ["all"];
    const set = new Set(result.packages.map(p => p.ecosystem));
    return ["all", ...Array.from(set).sort()];
  });

  const filtered = $derived(() => {
    if (!result) return [];
    return result.packages.filter(p => {
      const matchSearch = !search || p.name.toLowerCase().includes(search.toLowerCase())
        || p.version.toLowerCase().includes(search.toLowerCase())
        || p.license.toLowerCase().includes(search.toLowerCase());
      const matchEco = ecoFilter === "all" || p.ecosystem === ecoFilter;
      return matchSearch && matchEco;
    });
  });

  async function loadSbom() {
    loading = true;
    result = null;
    try {
      result = await sbomImage(imageRef);
    } catch (e: any) {
      toast.error(`Failed to generate SBOM: ${e}`);
    } finally {
      loading = false;
    }
  }

  $effect(() => { if (open && !result) loadSbom(); });

  function downloadSbom() {
    if (!result?.raw_output) return;
    const blob = new Blob([result.raw_output], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `${imageName.replace(/[:/]/g, "_")}_sbom.spdx.json`;
    a.click();
    URL.revokeObjectURL(url);
  }

  function ecoColor(eco: string) {
    const colors: Record<string, string> = {
      npm: "bg-red-100 text-red-700 dark:bg-red-900/30 dark:text-red-400",
      pypi: "bg-blue-100 text-blue-700 dark:bg-blue-900/30 dark:text-blue-400",
      cargo: "bg-orange-100 text-orange-700 dark:bg-orange-900/30 dark:text-orange-400",
      go: "bg-cyan-100 text-cyan-700 dark:bg-cyan-900/30 dark:text-cyan-400",
      deb: "bg-purple-100 text-purple-700 dark:bg-purple-900/30 dark:text-purple-400",
      apk: "bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400",
      maven: "bg-yellow-100 text-yellow-700 dark:bg-yellow-900/30 dark:text-yellow-400",
      gem: "bg-pink-100 text-pink-700 dark:bg-pink-900/30 dark:text-pink-400",
      rpm: "bg-indigo-100 text-indigo-700 dark:bg-indigo-900/30 dark:text-indigo-400",
    };
    return colors[eco] ?? "bg-muted text-muted-foreground";
  }
</script>

<Dialog.Root {open} onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-4xl max-h-[85vh] flex flex-col">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Shield class="h-5 w-5" />
        SBOM — {imageName}
      </Dialog.Title>
      <Dialog.Description>
        Software Bill of Materials — all packages and dependencies in this image.
      </Dialog.Description>
    </Dialog.Header>

    {#if loading}
      <div class="flex items-center justify-center h-48 text-muted-foreground gap-2">
        <RefreshCw class="h-5 w-5 animate-spin" />
        Generating SBOM via Docker Scout...
      </div>
    {:else if !result?.available}
      <div class="flex flex-col items-center justify-center h-48 gap-3">
        <AlertCircle class="h-10 w-10 text-muted-foreground" />
        <p class="text-sm text-muted-foreground text-center max-w-sm">{result?.raw_output ?? "SBOM unavailable"}</p>
        <Button variant="outline" size="sm" onclick={loadSbom}>Retry</Button>
      </div>
    {:else}
      <!-- Stats bar -->
      <div class="flex items-center gap-4 py-2 px-1 border rounded-md bg-muted/30 text-sm">
        <span class="font-medium ml-2">{result.total_packages} packages</span>
        <span class="text-muted-foreground">·</span>
        <span class="text-muted-foreground">Format: {result.format.toUpperCase()}</span>
        <span class="text-muted-foreground">·</span>
        <span class="text-muted-foreground">Generated: {new Date(result.generated_at).toLocaleString()}</span>
        <div class="ml-auto flex gap-2">
          <Button variant="ghost" size="sm" onclick={loadSbom}>
            <RefreshCw class="h-4 w-4 mr-1" />Refresh
          </Button>
          <Button variant="outline" size="sm" onclick={downloadSbom}>
            <Download class="h-4 w-4 mr-1" />Download SPDX
          </Button>
        </div>
      </div>

      <!-- Filters -->
      <div class="flex gap-2">
        <div class="relative flex-1">
          <PackageSearch class="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-muted-foreground" />
          <Input bind:value={search} placeholder="Search packages..." class="pl-9" />
        </div>
        <Select.Root type="single" bind:value={ecoFilter}>
          <Select.Trigger class="w-36">
            {ecoFilter === "all" ? "All ecosystems" : ecoFilter}
          </Select.Trigger>
          <Select.Content>
            {#each ecosystems() as eco}
              <Select.Item value={eco}>{eco === "all" ? "All ecosystems" : eco}</Select.Item>
            {/each}
          </Select.Content>
        </Select.Root>
      </div>

      <!-- Package table -->
      <div class="flex-1 overflow-y-auto border rounded-md">
        {#if filtered().length === 0}
          <div class="flex items-center justify-center h-32 text-muted-foreground text-sm">
            No packages match the current filter
          </div>
        {:else}
          <Table.Root>
            <Table.Header class="sticky top-0 bg-background z-10">
              <Table.Row>
                <Table.Head>Package</Table.Head>
                <Table.Head>Version</Table.Head>
                <Table.Head>Ecosystem</Table.Head>
                <Table.Head>License</Table.Head>
              </Table.Row>
            </Table.Header>
            <Table.Body>
              {#each filtered() as pkg}
                <Table.Row>
                  <Table.Cell class="font-mono text-sm font-medium">{pkg.name}</Table.Cell>
                  <Table.Cell class="font-mono text-sm text-muted-foreground">{pkg.version}</Table.Cell>
                  <Table.Cell>
                    <span class="px-2 py-0.5 rounded-full text-xs font-medium {ecoColor(pkg.ecosystem)}">{pkg.ecosystem}</span>
                  </Table.Cell>
                  <Table.Cell class="text-sm">
                    {#if pkg.license === "NOASSERTION" || pkg.license === "NONE"}
                      <span class="text-muted-foreground">{pkg.license}</span>
                    {:else}
                      <Badge variant="outline" class="font-normal text-xs">{pkg.license.slice(0, 40)}</Badge>
                    {/if}
                  </Table.Cell>
                </Table.Row>
              {/each}
            </Table.Body>
          </Table.Root>
        {/if}
      </div>
      <p class="text-xs text-muted-foreground">Showing {filtered().length} of {result.total_packages} packages</p>
    {/if}

    <Dialog.Footer>
      <Button variant="outline" onclick={() => onOpenChange(false)}>Close</Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
