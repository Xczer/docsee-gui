<script lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from "$lib/components/ui/card";
import {
  ArrowRight,
  Container as ContainerIcon,
  HardDrive,
  Activity,
  Network,
  Database,
  Layers,
  Zap,
} from "lucide-svelte";

const actions = [
  {
    href: "/containers",
    icon: ContainerIcon,
    title: "Create Container",
    description: "Launch a new container",
    color: "text-green-600",
    bgColor: "bg-green-500/10",
    hoverBorder: "hover:border-green-500/40",
  },
  {
    href: "/images",
    icon: HardDrive,
    title: "Pull Image",
    description: "Download from registry",
    color: "text-blue-600",
    bgColor: "bg-blue-500/10",
    hoverBorder: "hover:border-blue-500/40",
  },
  {
    href: "/volumes",
    icon: Database,
    title: "Manage Volumes",
    description: "Browse and backup data",
    color: "text-purple-600",
    bgColor: "bg-purple-500/10",
    hoverBorder: "hover:border-purple-500/40",
  },
  {
    href: "/networks",
    icon: Network,
    title: "Networks",
    description: "View and create networks",
    color: "text-orange-600",
    bgColor: "bg-orange-500/10",
    hoverBorder: "hover:border-orange-500/40",
  },
];
</script>

<Card class="border-2 hover:border-muted-foreground/20 transition-colors h-full">
  <CardHeader class="pb-3">
    <CardTitle class="text-sm font-medium flex items-center gap-2">
      <Zap class="h-4 w-4 text-muted-foreground" />
      Quick Actions
    </CardTitle>
  </CardHeader>
  <CardContent>
    <div class="grid gap-3 sm:grid-cols-2">
      {#each actions as action}
        <a href={action.href} class="group">
          <div class="flex items-center gap-3 rounded-lg border-2 p-3 {action.hoverBorder} transition-all cursor-pointer group-hover:shadow-sm">
            <div class="rounded-lg {action.bgColor} p-2 shrink-0">
              <action.icon class="h-4 w-4 {action.color}" />
            </div>
            <div class="flex-1 min-w-0">
              <p class="font-medium text-sm">{action.title}</p>
              <p class="text-xs text-muted-foreground">{action.description}</p>
            </div>
            <ArrowRight class="h-4 w-4 text-muted-foreground opacity-0 group-hover:opacity-100 transition-opacity shrink-0" />
          </div>
        </a>
      {/each}
    </div>
  </CardContent>
</Card>
