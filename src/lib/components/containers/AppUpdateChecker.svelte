<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Badge } from "$lib/components/ui/badge";
  import { checkAppUpdate, type AppUpdateInfo } from "$lib/services/tauri-commands";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { ArrowUpCircle, RefreshCw } from "lucide-svelte";
  import { toast } from "svelte-sonner";
  import { onMount } from "svelte";

  let updateInfo = $state<AppUpdateInfo | null>(null);
  let checking = $state(false);
  let showDialog = $state(false);

  async function checkUpdate(silent = true) {
    checking = true;
    try {
      updateInfo = await checkAppUpdate();
      if (updateInfo.update_available) {
        showDialog = true;
      } else if (!silent) {
        toast.success(`You're on the latest version (${updateInfo.current_version})`);
      }
    } catch {
      if (!silent) toast.error("Failed to check for updates");
    } finally {
      checking = false;
    }
  }

  onMount(() => {
    // small delay so it doesnt fire while app is still booting
    setTimeout(() => checkUpdate(true), 3000);
  });
</script>

{#if updateInfo?.update_available}
  <Button
    variant="ghost"
    size="sm"
    onclick={() => showDialog = true}
    class="text-yellow-500 hover:text-yellow-400"
    title="Update available"
  >
    <ArrowUpCircle class="h-4 w-4" />
    <span class="ml-1 text-xs">Update</span>
  </Button>
{:else}
  <Button
    variant="ghost"
    size="icon"
    onclick={() => checkUpdate(false)}
    disabled={checking}
    title="Check for updates"
    class="h-8 w-8"
  >
    <RefreshCw class="h-3.5 w-3.5 {checking ? 'animate-spin' : ''}" />
  </Button>
{/if}

<Dialog.Root bind:open={showDialog}>
  <Dialog.Content class="max-w-md">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <ArrowUpCircle class="h-5 w-5 text-yellow-500" />
        Update Available
      </Dialog.Title>
    </Dialog.Header>

    {#if updateInfo}
      <div class="space-y-3 py-2">
        <div class="flex items-center justify-between">
          <span class="text-sm text-muted-foreground">Current version</span>
          <Badge variant="outline">v{updateInfo.current_version}</Badge>
        </div>
        <div class="flex items-center justify-between">
          <span class="text-sm text-muted-foreground">Latest version</span>
          <Badge class="bg-green-600 text-white">v{updateInfo.latest_version}</Badge>
        </div>
        {#if updateInfo.published_at}
          <div class="flex items-center justify-between">
            <span class="text-sm text-muted-foreground">Released</span>
            <span class="text-sm">{new Date(updateInfo.published_at).toLocaleDateString()}</span>
          </div>
        {/if}
        {#if updateInfo.release_notes}
          <div class="space-y-1">
            <p class="text-sm font-medium">What's new</p>
            <div class="bg-muted p-3 rounded-md text-sm max-h-40 overflow-y-auto whitespace-pre-wrap">
              {updateInfo.release_notes.slice(0, 500)}{updateInfo.release_notes.length > 500 ? "..." : ""}
            </div>
          </div>
        {/if}
      </div>
    {/if}

    <Dialog.Footer>
      <Button variant="outline" onclick={() => showDialog = false}>Later</Button>
      {#if updateInfo?.release_url}
        <Button onclick={() => { openUrl(updateInfo!.release_url); showDialog = false; }}>
          <ArrowUpCircle class="h-4 w-4 mr-2" />
          Download Update
        </Button>
      {/if}
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
