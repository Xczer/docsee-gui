<script lang="ts">
import * as Command from "$lib/components/ui/command";
import {
  Container,
  HardDrive,
  Network,
  Database,
  Settings,
  Home,
  Activity,
  Search,
  Zap,
} from "lucide-svelte";
import { goto } from "$app/navigation";
import { containersStore } from "$lib/stores/containers.svelte";

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

let { open, onOpenChange }: Props = $props();

const containers = $derived(containersStore.containers);

const navigationItems = [
  { name: "Dashboard", href: "/", icon: Home, description: "Overview and stats" },
  { name: "Containers", href: "/containers", icon: Container, description: "Manage containers" },
  { name: "Images", href: "/images", icon: HardDrive, description: "Manage images" },
  { name: "Volumes", href: "/volumes", icon: Database, description: "Manage volumes" },
  { name: "Networks", href: "/networks", icon: Network, description: "Manage networks" },
  { name: "Events", href: "/events", icon: Zap, description: "Docker event stream" },
  { name: "Settings", href: "/settings", icon: Settings, description: "App settings" },
];

function handleSelect(href: string) {
  goto(href);
  onOpenChange(false);
}

function handleContainerSelect(id: string) {
  goto("/containers");
  onOpenChange(false);
}
</script>

<Command.Dialog open={open} onOpenChange={onOpenChange}>
  <Command.Input placeholder="Search pages, containers..." />
  <Command.List>
    <Command.Empty>No results found.</Command.Empty>
    <Command.Group heading="Navigation">
      {#each navigationItems as item}
        {@const Icon = item.icon}
        <Command.Item onSelect={() => handleSelect(item.href)}>
          <Icon class="mr-2 h-4 w-4" />
          <span>{item.name}</span>
          <span class="ml-auto text-xs text-muted-foreground">{item.description}</span>
        </Command.Item>
      {/each}
    </Command.Group>
    {#if containers.length > 0}
      <Command.Separator />
      <Command.Group heading="Containers">
        {#each containers.slice(0, 8) as container}
          <Command.Item onSelect={() => handleContainerSelect(container.id)}>
            <Container class="mr-2 h-4 w-4" />
            <span>{container.names[0]?.replace(/^\//, '') || container.id.substring(0, 12)}</span>
            <span class="ml-2 text-xs text-muted-foreground">{container.image}</span>
            <span class="ml-auto">
              <span class="inline-flex h-2 w-2 rounded-full {container.state === 'running' ? 'bg-green-500' : 'bg-gray-400'}"></span>
            </span>
          </Command.Item>
        {/each}
      </Command.Group>
    {/if}
  </Command.List>
</Command.Dialog>
