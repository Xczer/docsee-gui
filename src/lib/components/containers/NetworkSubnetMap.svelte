<script lang="ts">
  import {
    Network, RefreshCw, ZoomIn, ZoomOut, Info
  } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Dialog from "$lib/components/ui/dialog";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { Separator } from "$lib/components/ui/separator";
  import { getContainers } from "$lib/services/tauri-commands";
  import { invoke } from "@tauri-apps/api/core";
  import type { Network as NetworkType, NetworkContainer } from "$lib/types/network";
  import type { Container } from "$lib/types/container";
  import { toast } from "svelte-sonner";
  import { goto } from "$app/navigation";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  interface SubnetContainer {
    id: string;
    name: string;
    ipAddress: string;
    macAddress: string;
    state: string;
  }

  interface SubnetInfo {
    networkId: string;
    networkName: string;
    driver: string;
    subnet: string;
    gateway: string;
    containers: SubnetContainer[];
  }

  let subnets = $state<SubnetInfo[]>([]);
  let isLoading = $state(false);
  let error = $state<string | null>(null);
  let zoom = $state(1);
  let hoveredContainer = $state<{ subnet: SubnetInfo; container: SubnetContainer; x: number; y: number } | null>(null);

  // svg layout constants, tweak these to reshape the map
  const LANE_HEIGHT = 100;
  const LANE_PADDING = 20;
  const LEFT_LABEL_WIDTH = 220;
  const BAR_HEIGHT = 36;
  const BAR_WIDTH = 600;
  const NODE_RADIUS = 14;
  const SVG_PADDING = 30;

  const svgWidth = $derived(LEFT_LABEL_WIDTH + BAR_WIDTH + SVG_PADDING * 2);
  const svgHeight = $derived(Math.max(300, subnets.length * (LANE_HEIGHT + LANE_PADDING) + SVG_PADDING * 2 + 60));

  function getDriverColor(driver: string): { bg: string; border: string; text: string } {
    switch (driver) {
      case "bridge": return { bg: "#3b82f620", border: "#3b82f6", text: "#60a5fa" };
      case "host": return { bg: "#f59e0b20", border: "#f59e0b", text: "#fbbf24" };
      case "overlay": return { bg: "#8b5cf620", border: "#8b5cf6", text: "#a78bfa" };
      case "macvlan": return { bg: "#06b6d420", border: "#06b6d4", text: "#22d3ee" };
      case "ipvlan": return { bg: "#14b8a620", border: "#14b8a6", text: "#2dd4bf" };
      case "none": return { bg: "#6b728020", border: "#6b7280", text: "#9ca3af" };
      default: return { bg: "#6b728020", border: "#6b7280", text: "#9ca3af" };
    }
  }

  function getStatusColor(state: string): string {
    switch (state) {
      case "running": return "#22c55e";
      case "paused": return "#eab308";
      case "restarting": return "#f59e0b";
      default: return "#6b7280";
    }
  }

  function parseCIDR(cidr: string): { baseIP: number[]; prefixLen: number; totalIPs: number } | null {
    if (!cidr) return null;
    const parts = cidr.split("/");
    if (parts.length !== 2) return null;
    const ipParts = parts[0].split(".").map(Number);
    if (ipParts.length !== 4 || ipParts.some(isNaN)) return null;
    const prefixLen = parseInt(parts[1], 10);
    if (isNaN(prefixLen) || prefixLen < 0 || prefixLen > 32) return null;
    const totalIPs = Math.pow(2, 32 - prefixLen);
    return { baseIP: ipParts, prefixLen, totalIPs };
  }

  function ipToNumber(ip: string): number {
    // drop the /16 etc if docker gave us the ip with a suffix
    const cleanIp = ip.split("/")[0];
    const parts = cleanIp.split(".").map(Number);
    if (parts.length !== 4 || parts.some(isNaN)) return 0;
    return (parts[0] << 24) + (parts[1] << 16) + (parts[2] << 8) + parts[3];
  }

  // where to draw this ip on the bar, 0=left 1=right
  function getIPPosition(ip: string, subnet: string): number {
    const parsed = parseCIDR(subnet);
    if (!parsed) return 0.5;
    const baseNum = ipToNumber(parsed.baseIP.join("."));
    const ipNum = ipToNumber(ip);
    const offset = ipNum - baseNum;
    if (parsed.totalIPs <= 1) return 0.5;
    // keep nodes off the very edges
    const ratio = offset / parsed.totalIPs;
    return Math.max(0.05, Math.min(0.95, ratio));
  }

  function getSubnetRange(subnet: string): string {
    const parsed = parseCIDR(subnet);
    if (!parsed) return subnet;
    const base = parsed.baseIP.join(".");
    const endNum = ipToNumber(base) + parsed.totalIPs - 1;
    const end = [
      (endNum >>> 24) & 255,
      (endNum >>> 16) & 255,
      (endNum >>> 8) & 255,
      endNum & 255,
    ].join(".");
    return `${base} - ${end}`;
  }

  async function loadData() {
    isLoading = true;
    error = null;
    try {
      const networks: NetworkType[] = await invoke("get_networks");
      const containers: Container[] = await getContainers(true);

      // index by both full and short id, docker mixes the two
      const containerStateMap = new Map<string, { state: string; names: string[] }>();
      for (const c of containers) {
        containerStateMap.set(c.id, { state: c.state, names: c.names });
        containerStateMap.set(c.id.slice(0, 12), { state: c.state, names: c.names });
      }

      const subnetList: SubnetInfo[] = [];

      for (const net of networks) {
        const ipamConfig = net.ipam?.config?.[0];
        const subnet = ipamConfig?.subnet || "";
        const gateway = ipamConfig?.gateway || "";

        const subnetContainers: SubnetContainer[] = [];
        if (net.containers) {
          for (const [contId, contInfo] of Object.entries(net.containers)) {
            const stateInfo = containerStateMap.get(contId) || containerStateMap.get(contId.slice(0, 12));
            subnetContainers.push({
              id: contId,
              name: contInfo.name || stateInfo?.names?.[0]?.replace(/^\//, "") || contId.slice(0, 12),
              ipAddress: contInfo.ipv4_address || "",
              macAddress: contInfo.mac_address || "",
              state: stateInfo?.state || "unknown",
            });
          }
        }

        subnetList.push({
          networkId: net.id,
          networkName: net.name,
          driver: net.driver || "bridge",
          subnet,
          gateway,
          containers: subnetContainers,
        });
      }

      // busy networks up top, rest a-z
      subnetList.sort((a, b) => {
        if (a.containers.length > 0 && b.containers.length === 0) return -1;
        if (a.containers.length === 0 && b.containers.length > 0) return 1;
        return a.networkName.localeCompare(b.networkName);
      });

      subnets = subnetList;
    } catch (e: any) {
      error = typeof e === "string" ? e : e?.message || "Failed to load network data";
      toast.error("Failed to load network data");
    } finally {
      isLoading = false;
    }
  }

  function handleContainerClick(containerId: string) {
    onOpenChange(false);
    goto(`/containers?selected=${containerId}`);
  }

  function handleMouseEnter(e: MouseEvent, subnet: SubnetInfo, container: SubnetContainer) {
    const rect = (e.currentTarget as SVGElement).ownerSVGElement?.getBoundingClientRect();
    if (!rect) return;
    hoveredContainer = {
      subnet,
      container,
      x: e.clientX - rect.left,
      y: e.clientY - rect.top,
    };
  }

  function handleMouseLeave() {
    hoveredContainer = null;
  }

  function zoomIn() {
    zoom = Math.min(2, zoom + 0.2);
  }

  function zoomOut() {
    zoom = Math.max(0.4, zoom - 0.2);
  }

  function zoomReset() {
    zoom = 1;
  }

  $effect(() => {
    if (open) {
      loadData();
    }
  });
</script>

<Dialog.Root bind:open onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-[90vw] w-[90vw] h-[85vh] max-h-[85vh] flex flex-col p-0">
    <Dialog.Header class="px-6 pt-6 pb-2">
      <Dialog.Title class="flex items-center gap-2">
        <Network class="h-5 w-5" />
        Network Subnet Map
      </Dialog.Title>
      <Dialog.Description>
        Visual IP address map showing containers on network subnets.
      </Dialog.Description>
    </Dialog.Header>

    <div class="px-6 pb-2 flex items-center justify-between">
      <div class="flex items-center gap-4">
        <!-- Legend -->
        <div class="flex items-center gap-3 text-xs text-muted-foreground">
          <span class="flex items-center gap-1.5">
            <span class="w-2.5 h-2.5 rounded-full bg-green-500 inline-block"></span>
            Running
          </span>
          <span class="flex items-center gap-1.5">
            <span class="w-2.5 h-2.5 rounded-full bg-yellow-500 inline-block"></span>
            Paused
          </span>
          <span class="flex items-center gap-1.5">
            <span class="w-2.5 h-2.5 rounded-full bg-gray-500 inline-block"></span>
            Stopped
          </span>
        </div>
        <Separator orientation="vertical" class="h-4" />
        <!-- Driver legend -->
        <div class="flex items-center gap-2 text-xs text-muted-foreground">
          <Badge variant="outline" class="text-[10px] px-1.5 py-0 bg-blue-500/10 text-blue-400 border-blue-500/30">Bridge</Badge>
          <Badge variant="outline" class="text-[10px] px-1.5 py-0 bg-yellow-500/10 text-yellow-400 border-yellow-500/30">Host</Badge>
          <Badge variant="outline" class="text-[10px] px-1.5 py-0 bg-purple-500/10 text-purple-400 border-purple-500/30">Overlay</Badge>
          <Badge variant="outline" class="text-[10px] px-1.5 py-0 bg-gray-500/10 text-gray-400 border-gray-500/30">None</Badge>
        </div>
      </div>
      <div class="flex items-center gap-1">
        <Button variant="outline" size="icon" class="h-7 w-7" onclick={zoomOut}>
          <ZoomOut class="h-3.5 w-3.5" />
        </Button>
        <Button variant="outline" size="sm" class="h-7 px-2 text-xs" onclick={zoomReset}>
          {Math.round(zoom * 100)}%
        </Button>
        <Button variant="outline" size="icon" class="h-7 w-7" onclick={zoomIn}>
          <ZoomIn class="h-3.5 w-3.5" />
        </Button>
        <Separator orientation="vertical" class="h-4 mx-1" />
        <Button variant="outline" size="icon" class="h-7 w-7" onclick={loadData} disabled={isLoading}>
          <RefreshCw class="h-3.5 w-3.5 {isLoading ? 'animate-spin' : ''}" />
        </Button>
      </div>
    </div>

    <Separator />

    <ScrollArea class="flex-1">
      {#if isLoading && subnets.length === 0}
        <div class="flex items-center justify-center h-64 text-muted-foreground">
          <RefreshCw class="h-6 w-6 animate-spin mr-2" />
          Loading network data...
        </div>
      {:else if error}
        <div class="flex flex-col items-center justify-center h-64 text-muted-foreground">
          <Info class="h-8 w-8 mb-2 opacity-50" />
          <p class="text-sm">{error}</p>
          <Button variant="outline" size="sm" class="mt-4" onclick={loadData}>Retry</Button>
        </div>
      {:else if subnets.length === 0}
        <div class="flex flex-col items-center justify-center h-64 text-muted-foreground">
          <Network class="h-8 w-8 mb-2 opacity-50" />
          <p class="text-sm">No networks found</p>
        </div>
      {:else}
        <div class="p-4 overflow-auto" style="transform-origin: top left;">
          <div style="transform: scale({zoom}); transform-origin: top left; width: {svgWidth}px;">
            <svg
              width={svgWidth}
              height={svgHeight}
              viewBox="0 0 {svgWidth} {svgHeight}"
              class="block"
            >
              <!-- Network lanes -->
              {#each subnets as subnet, laneIdx}
                {@const laneY = SVG_PADDING + laneIdx * (LANE_HEIGHT + LANE_PADDING)}
                {@const colors = getDriverColor(subnet.driver)}
                {@const barX = LEFT_LABEL_WIDTH}
                {@const barY = laneY + 35}

                <!-- Lane background -->
                <rect
                  x={SVG_PADDING}
                  y={laneY}
                  width={svgWidth - SVG_PADDING * 2}
                  height={LANE_HEIGHT}
                  rx="8"
                  fill={colors.bg}
                  stroke={colors.border}
                  stroke-width="1"
                  opacity="0.5"
                />

                <!-- Network name -->
                <text
                  x={SVG_PADDING + 12}
                  y={laneY + 18}
                  fill={colors.text}
                  font-size="13"
                  font-weight="600"
                  font-family="ui-monospace, monospace"
                >
                  {subnet.networkName}
                </text>

                <!-- Driver badge -->
                <rect
                  x={SVG_PADDING + 12}
                  y={laneY + 24}
                  width={subnet.driver.length * 7 + 12}
                  height="16"
                  rx="3"
                  fill={colors.border}
                  opacity="0.2"
                />
                <text
                  x={SVG_PADDING + 18}
                  y={laneY + 36}
                  fill={colors.text}
                  font-size="9"
                  font-weight="500"
                  font-family="ui-sans-serif, system-ui, sans-serif"
                >
                  {subnet.driver}
                </text>

                <!-- Subnet CIDR -->
                {#if subnet.subnet}
                  <text
                    x={SVG_PADDING + 12}
                    y={laneY + 56}
                    fill={colors.text}
                    font-size="10"
                    opacity="0.7"
                    font-family="ui-monospace, monospace"
                  >
                    {subnet.subnet}
                  </text>
                {/if}

                <!-- Gateway -->
                {#if subnet.gateway}
                  <text
                    x={SVG_PADDING + 12}
                    y={laneY + 70}
                    fill={colors.text}
                    font-size="9"
                    opacity="0.5"
                    font-family="ui-monospace, monospace"
                  >
                    GW: {subnet.gateway}
                  </text>
                {/if}

                <!-- Subnet bar -->
                <rect
                  x={barX}
                  y={barY}
                  width={BAR_WIDTH}
                  height={BAR_HEIGHT}
                  rx="6"
                  fill={colors.bg}
                  stroke={colors.border}
                  stroke-width="0.5"
                  opacity="0.8"
                />

                <!-- Subnet range text -->
                {#if subnet.subnet}
                  <text
                    x={barX + BAR_WIDTH / 2}
                    y={barY + BAR_HEIGHT + 14}
                    fill={colors.text}
                    font-size="8"
                    text-anchor="middle"
                    opacity="0.4"
                    font-family="ui-monospace, monospace"
                  >
                    {getSubnetRange(subnet.subnet)}
                  </text>
                {/if}

                <!-- Gateway marker -->
                {#if subnet.gateway && subnet.subnet}
                  {@const gwPos = getIPPosition(subnet.gateway, subnet.subnet)}
                  {@const gwX = barX + gwPos * BAR_WIDTH}
                  <line
                    x1={gwX}
                    y1={barY}
                    x2={gwX}
                    y2={barY + BAR_HEIGHT}
                    stroke={colors.border}
                    stroke-width="1"
                    stroke-dasharray="3,3"
                    opacity="0.5"
                  />
                  <text
                    x={gwX}
                    y={barY - 4}
                    fill={colors.text}
                    font-size="8"
                    text-anchor="middle"
                    opacity="0.5"
                    font-family="ui-monospace, monospace"
                  >
                    GW
                  </text>
                {/if}

                <!-- Container nodes -->
                {#each subnet.containers as container, cIdx}
                  {@const pos = subnet.subnet ? getIPPosition(container.ipAddress, subnet.subnet) : (cIdx + 1) / (subnet.containers.length + 1)}
                  {@const cx = barX + pos * BAR_WIDTH}
                  {@const cy = barY + BAR_HEIGHT / 2}
                  {@const statusColor = getStatusColor(container.state)}

                  <!-- svelte-ignore a11y_no_static_element_interactions -->
                  <!-- Container node -->
                  <g
                    class="cursor-pointer"
                    onclick={() => handleContainerClick(container.id)}
                    onmouseenter={(e: MouseEvent) => handleMouseEnter(e, subnet, container)}
                    onmouseleave={handleMouseLeave}
                    role="button"
                    tabindex="0"
                    onkeydown={(e: KeyboardEvent) => { if (e.key === 'Enter' || e.key === ' ') handleContainerClick(container.id); }}
                  >
                    <!-- Outer ring (status) -->
                    <circle
                      cx={cx}
                      cy={cy}
                      r={NODE_RADIUS}
                      fill="hsl(var(--background))"
                      stroke={statusColor}
                      stroke-width="2.5"
                    />
                    <!-- Inner fill -->
                    <circle
                      cx={cx}
                      cy={cy}
                      r={NODE_RADIUS - 4}
                      fill={statusColor}
                      opacity="0.3"
                    />
                    <!-- first letter of the name inside the node -->
                    <text
                      x={cx}
                      y={cy + 1}
                      text-anchor="middle"
                      dominant-baseline="middle"
                      fill={statusColor}
                      font-size="10"
                      font-weight="700"
                      font-family="ui-sans-serif, system-ui, sans-serif"
                    >
                      {container.name.charAt(0).toUpperCase()}
                    </text>

                    <!-- Container name label -->
                    <text
                      x={cx}
                      y={cy - NODE_RADIUS - 5}
                      text-anchor="middle"
                      fill="hsl(var(--foreground))"
                      font-size="9"
                      font-weight="500"
                      font-family="ui-sans-serif, system-ui, sans-serif"
                      opacity="0.8"
                    >
                      {container.name.length > 16 ? container.name.slice(0, 14) + ".." : container.name}
                    </text>

                    <!-- IP address label -->
                    <text
                      x={cx}
                      y={cy + NODE_RADIUS + 12}
                      text-anchor="middle"
                      fill="hsl(var(--muted-foreground))"
                      font-size="8"
                      font-family="ui-monospace, monospace"
                    >
                      {container.ipAddress.split("/")[0]}
                    </text>
                  </g>
                {/each}

                <!-- Empty state for lane -->
                {#if subnet.containers.length === 0}
                  <text
                    x={barX + BAR_WIDTH / 2}
                    y={barY + BAR_HEIGHT / 2 + 1}
                    text-anchor="middle"
                    dominant-baseline="middle"
                    fill={colors.text}
                    font-size="10"
                    opacity="0.4"
                    font-style="italic"
                    font-family="ui-sans-serif, system-ui, sans-serif"
                  >
                    No containers
                  </text>
                {/if}

                <!-- Container count badge -->
                <text
                  x={barX + BAR_WIDTH + 12}
                  y={barY + BAR_HEIGHT / 2 + 1}
                  dominant-baseline="middle"
                  fill="hsl(var(--muted-foreground))"
                  font-size="10"
                  font-family="ui-sans-serif, system-ui, sans-serif"
                >
                  {subnet.containers.length}
                </text>
              {/each}

              <!-- Tooltip -->
              {#if hoveredContainer}
                {@const tx = Math.min(hoveredContainer.x + 10, svgWidth - 210)}
                {@const ty = Math.max(hoveredContainer.y - 90, 10)}
                <g>
                  <rect
                    x={tx}
                    y={ty}
                    width="200"
                    height="80"
                    rx="6"
                    fill="hsl(var(--popover))"
                    stroke="hsl(var(--border))"
                    stroke-width="1"
                    filter="drop-shadow(0 4px 6px rgba(0,0,0,0.3))"
                  />
                  <text x={tx + 10} y={ty + 18} fill="hsl(var(--foreground))" font-size="11" font-weight="600" font-family="ui-sans-serif, system-ui, sans-serif">
                    {hoveredContainer.container.name}
                  </text>
                  <text x={tx + 10} y={ty + 34} fill="hsl(var(--muted-foreground))" font-size="10" font-family="ui-monospace, monospace">
                    IP: {hoveredContainer.container.ipAddress.split("/")[0]}
                  </text>
                  <text x={tx + 10} y={ty + 48} fill="hsl(var(--muted-foreground))" font-size="10" font-family="ui-monospace, monospace">
                    MAC: {hoveredContainer.container.macAddress || "N/A"}
                  </text>
                  <text x={tx + 10} y={ty + 62} fill={getStatusColor(hoveredContainer.container.state)} font-size="10" font-weight="500" font-family="ui-sans-serif, system-ui, sans-serif">
                    Status: {hoveredContainer.container.state}
                  </text>
                  <text x={tx + 10} y={ty + 74} fill="hsl(var(--muted-foreground))" font-size="9" font-family="ui-sans-serif, system-ui, sans-serif">
                    Network: {hoveredContainer.subnet.networkName}
                  </text>
                </g>
              {/if}
            </svg>
          </div>
        </div>
      {/if}
    </ScrollArea>

    <!-- Footer summary -->
    {#if subnets.length > 0}
      <div class="px-6 py-3 border-t flex items-center justify-between text-xs text-muted-foreground">
        <div class="flex items-center gap-4">
          <span>{subnets.length} network{subnets.length === 1 ? "" : "s"}</span>
          <span>{subnets.reduce((sum, s) => sum + s.containers.length, 0)} container{subnets.reduce((sum, s) => sum + s.containers.length, 0) === 1 ? "" : "s"} connected</span>
        </div>
        <div class="flex items-center gap-2">
          {#each [...new Set(subnets.map(s => s.driver))] as driver}
            {@const colors = getDriverColor(driver)}
            <Badge variant="outline" class="text-[10px] px-1.5 py-0" style="background: {colors.bg}; color: {colors.text}; border-color: {colors.border}">
              {driver}: {subnets.filter(s => s.driver === driver).length}
            </Badge>
          {/each}
        </div>
      </div>
    {/if}
  </Dialog.Content>
</Dialog.Root>
