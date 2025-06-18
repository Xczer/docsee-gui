<script lang="ts">
import { dashboardStore } from "$lib/stores/dashboard.svelte";
import ContainerSummaryWidget from "./ContainerSummaryWidget.svelte";
import ResourceUsageWidget from "./ResourceUsageWidget.svelte";
import RecentEventsWidget from "./RecentEventsWidget.svelte";
import QuickActionsWidget from "./QuickActionsWidget.svelte";
import type { DashboardWidget } from "$lib/types/dashboard";

const visibleWidgets = $derived(dashboardStore.visibleWidgets);

function getColSpanClass(size: string): string {
  switch (size) {
    case "small": return "lg:col-span-1";
    case "medium": return "lg:col-span-2";
    case "large": return "lg:col-span-3";
    default: return "lg:col-span-1";
  }
}
</script>

{#if visibleWidgets.length === 0}
  <div class="text-center py-12 text-muted-foreground">
    <p class="text-sm">No widgets visible. Open the configuration dialog to add some.</p>
  </div>
{:else}
  <div class="grid gap-6 grid-cols-1 lg:grid-cols-3">
    {#each visibleWidgets as widget (widget.id)}
      <div class={getColSpanClass(widget.size)}>
        {#if widget.type === "container-summary"}
          <ContainerSummaryWidget />
        {:else if widget.type === "resource-usage"}
          <ResourceUsageWidget />
        {:else if widget.type === "recent-events"}
          <RecentEventsWidget />
        {:else if widget.type === "quick-actions"}
          <QuickActionsWidget />
        {:else if widget.type === "container-chart"}
          <ContainerSummaryWidget />
        {:else if widget.type === "disk-usage"}
          <ResourceUsageWidget />
        {/if}
      </div>
    {/each}
  </div>
{/if}
