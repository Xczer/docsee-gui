<script lang="ts">
  import {
    Network,
    Globe,
    Router,
    Monitor,
    Wifi,
    Shield,
    Container,
    Copy,
    Hash,
    Clock,
    Tag,
    Settings,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Card from "$lib/components/ui/card";
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Table from "$lib/components/ui/table";
  import { Separator } from "$lib/components/ui/separator";
  import { ScrollArea } from "$lib/components/ui/scroll-area";

  import type { Network as NetworkType } from "$lib/types/network";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    network: NetworkType;
  }

  const { open, onOpenChange, network }: Props = $props();

  // network.containers is a keyed object, flatten to a list
  const connectedContainers = $derived(() => {
    if (!network.containers) return [];
    return Object.entries(network.containers).map(([id, container]) => ({
      id,
      ...container,
    }));
  });

  const ipamConfigs = $derived(() => {
    if (!network.ipam?.config) return [];
    return network.ipam.config;
  });

  const optionEntries = $derived(() => {
    if (!network.options) return [];
    return Object.entries(network.options);
  });

  const labelEntries = $derived(() => {
    if (!network.labels) return [];
    return Object.entries(network.labels);
  });

  function formatCreated(created: string): string {
    try {
      return new Date(created).toLocaleString();
    } catch {
      return created;
    }
  }

  async function copyToClipboard(value: string, label: string) {
    try {
      await navigator.clipboard.writeText(value);
      toast.success(`${label} copied to clipboard`);
    } catch {
      toast.error("Failed to copy to clipboard");
    }
  }

  function getDriverIcon(driver: string) {
    switch (driver) {
      case "bridge":
        return Router;
      case "overlay":
        return Globe;
      case "host":
        return Monitor;
      case "macvlan":
        return Wifi;
      default:
        return Network;
    }
  }
</script>

<Sheet.Root {open} {onOpenChange}>
  <Sheet.Content side="right" class="w-full sm:max-w-2xl flex flex-col">
    <Sheet.Header class="flex-shrink-0">
      <div class="flex items-center justify-between">
        <div class="space-y-1">
          <Sheet.Title class="flex items-center gap-2">
            <Network class="h-5 w-5" />
            Network Details
          </Sheet.Title>
          <Sheet.Description>
            Inspecting <span class="font-mono font-medium">{network.name}</span>
          </Sheet.Description>
        </div>
      </div>
    </Sheet.Header>

    <div class="flex-1 mt-6 min-h-0 overflow-y-auto">
      <div class="space-y-6 pb-6">
        <!-- General Info -->
        <Card.Root>
          <Card.Header class="pb-3">
            <Card.Title class="text-base flex items-center gap-2">
              <Settings class="h-4 w-4" />
              General Info
            </Card.Title>
          </Card.Header>
          <Card.Content class="space-y-3">
            <div class="grid grid-cols-[120px_1fr] gap-y-3 gap-x-4 text-sm">
              <span class="text-muted-foreground font-medium">Name</span>
              <div class="flex items-center gap-2">
                <span class="font-mono">{network.name}</span>
                <Button
                  variant="ghost"
                  size="icon"
                  class="h-6 w-6"
                  onclick={() => copyToClipboard(network.name, "Name")}
                >
                  <Copy class="h-3 w-3" />
                </Button>
              </div>

              <span class="text-muted-foreground font-medium">ID</span>
              <div class="flex items-center gap-2">
                <span class="font-mono text-xs truncate">{network.id}</span>
                <Button
                  variant="ghost"
                  size="icon"
                  class="h-6 w-6 shrink-0"
                  onclick={() => copyToClipboard(network.id, "ID")}
                >
                  <Copy class="h-3 w-3" />
                </Button>
              </div>

              <span class="text-muted-foreground font-medium">Driver</span>
              <div class="flex items-center gap-2">
                <Badge variant="outline" class="gap-1">
                  {network.driver}
                </Badge>
              </div>

              <span class="text-muted-foreground font-medium">Scope</span>
              <Badge variant="secondary" class="w-fit">{network.scope}</Badge>

              <span class="text-muted-foreground font-medium">Internal</span>
              <Badge variant={network.internal ? "default" : "outline"} class="w-fit">
                {network.internal ? "Yes" : "No"}
              </Badge>

              <span class="text-muted-foreground font-medium">Attachable</span>
              <Badge variant={network.attachable ? "default" : "outline"} class="w-fit">
                {network.attachable ? "Yes" : "No"}
              </Badge>

              <span class="text-muted-foreground font-medium">IPv6</span>
              <Badge variant={network.enable_ipv6 ? "default" : "outline"} class="w-fit">
                {network.enable_ipv6 ? "Enabled" : "Disabled"}
              </Badge>

              <span class="text-muted-foreground font-medium">Created</span>
              <div class="flex items-center gap-1.5 text-muted-foreground">
                <Clock class="h-3 w-3" />
                <span>{formatCreated(network.created)}</span>
              </div>
            </div>
          </Card.Content>
        </Card.Root>

        <!-- IPAM Config -->
        {#if ipamConfigs().length > 0}
          <Card.Root>
            <Card.Header class="pb-3">
              <Card.Title class="text-base flex items-center gap-2">
                <Hash class="h-4 w-4" />
                IPAM Configuration
              </Card.Title>
              {#if network.ipam?.driver}
                <p class="text-sm text-muted-foreground">
                  Driver: <span class="font-mono">{network.ipam.driver}</span>
                </p>
              {/if}
            </Card.Header>
            <Card.Content class="p-0">
              <Table.Root>
                <Table.Header>
                  <Table.Row>
                    <Table.Head>Subnet</Table.Head>
                    <Table.Head>Gateway</Table.Head>
                    <Table.Head>IP Range</Table.Head>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {#each ipamConfigs() as config}
                    <Table.Row>
                      <Table.Cell class="font-mono text-sm">
                        {config.subnet || "-"}
                      </Table.Cell>
                      <Table.Cell class="font-mono text-sm">
                        {config.gateway || "-"}
                      </Table.Cell>
                      <Table.Cell class="font-mono text-sm">
                        {config.ip_range || "-"}
                      </Table.Cell>
                    </Table.Row>
                  {/each}
                </Table.Body>
              </Table.Root>
            </Card.Content>
          </Card.Root>
        {/if}

        <!-- Connected Containers -->
        <Card.Root>
          <Card.Header class="pb-3">
            <Card.Title class="text-base flex items-center gap-2">
              <Container class="h-4 w-4" />
              Connected Containers
              <Badge variant="secondary" class="ml-1">
                {connectedContainers().length}
              </Badge>
            </Card.Title>
          </Card.Header>
          <Card.Content class="p-0">
            {#if connectedContainers().length === 0}
              <div class="flex flex-col items-center justify-center py-8 text-center">
                <Container class="mb-3 h-8 w-8 text-muted-foreground/50" />
                <p class="text-sm text-muted-foreground">
                  No containers connected to this network
                </p>
              </div>
            {:else}
              <div class="overflow-x-auto">
                <Table.Root>
                  <Table.Header>
                    <Table.Row>
                      <Table.Head>Name</Table.Head>
                      <Table.Head>IPv4 Address</Table.Head>
                      <Table.Head>MAC Address</Table.Head>
                    </Table.Row>
                  </Table.Header>
                  <Table.Body>
                    {#each connectedContainers() as container}
                      <Table.Row>
                        <Table.Cell>
                          <div class="flex items-center gap-2">
                            <Container class="h-3.5 w-3.5 text-muted-foreground" />
                            <span class="font-medium">{container.name || container.id.substring(0, 12)}</span>
                          </div>
                        </Table.Cell>
                        <Table.Cell class="font-mono text-sm">
                          {container.ipv4_address || "-"}
                        </Table.Cell>
                        <Table.Cell class="font-mono text-sm text-muted-foreground">
                          {container.mac_address || "-"}
                        </Table.Cell>
                      </Table.Row>
                    {/each}
                  </Table.Body>
                </Table.Root>
              </div>
            {/if}
          </Card.Content>
        </Card.Root>

        <!-- Options -->
        {#if optionEntries().length > 0}
          <Card.Root>
            <Card.Header class="pb-3">
              <Card.Title class="text-base flex items-center gap-2">
                <Settings class="h-4 w-4" />
                Options
              </Card.Title>
            </Card.Header>
            <Card.Content class="p-0">
              <Table.Root>
                <Table.Header>
                  <Table.Row>
                    <Table.Head>Key</Table.Head>
                    <Table.Head>Value</Table.Head>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {#each optionEntries() as [key, value]}
                    <Table.Row>
                      <Table.Cell class="font-mono text-sm font-medium">{key}</Table.Cell>
                      <Table.Cell class="font-mono text-sm text-muted-foreground">{value}</Table.Cell>
                    </Table.Row>
                  {/each}
                </Table.Body>
              </Table.Root>
            </Card.Content>
          </Card.Root>
        {/if}

        <!-- Labels -->
        {#if labelEntries().length > 0}
          <Card.Root>
            <Card.Header class="pb-3">
              <Card.Title class="text-base flex items-center gap-2">
                <Tag class="h-4 w-4" />
                Labels
              </Card.Title>
            </Card.Header>
            <Card.Content class="p-0">
              <Table.Root>
                <Table.Header>
                  <Table.Row>
                    <Table.Head>Key</Table.Head>
                    <Table.Head>Value</Table.Head>
                  </Table.Row>
                </Table.Header>
                <Table.Body>
                  {#each labelEntries() as [key, value]}
                    <Table.Row>
                      <Table.Cell class="font-mono text-sm font-medium truncate max-w-[200px]" title={key}>{key}</Table.Cell>
                      <Table.Cell class="font-mono text-sm text-muted-foreground truncate max-w-[300px]" title={value}>{value}</Table.Cell>
                    </Table.Row>
                  {/each}
                </Table.Body>
              </Table.Root>
            </Card.Content>
          </Card.Root>
        {/if}
      </div>
    </div>
  </Sheet.Content>
</Sheet.Root>
