<!-- Webhook / REST API Configuration -->
<script lang="ts">
  import * as Card from "$lib/components/ui/card";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Switch } from "$lib/components/ui/switch";
  import { Badge } from "$lib/components/ui/badge";
  import { invoke } from "@tauri-apps/api/core";
  import { Webhook, Copy, RefreshCw, Terminal } from "lucide-svelte";
  import { toast } from "svelte-sonner";
  import { onMount } from "svelte";

  interface WebhookStatus {
    running: boolean;
    port: number;
    address: string;
  }

  interface WebhookConfig {
    enabled: boolean;
    port: number;
    api_key: string;
  }

  let port = $state(9200);
  let apiKey = $state("");
  let enabled = $state(false);
  let status = $state<WebhookStatus | null>(null);
  let saving = $state(false);

  const baseUrl = $derived(status?.running ? status.address : `http://127.0.0.1:${port}`);

  const endpoints = $derived([
    { method: "GET",  path: "/api/health",                  desc: "Health check" },
    { method: "POST", path: "/api/containers/{id}/start",   desc: "Start a container" },
    { method: "POST", path: "/api/containers/{id}/stop",    desc: "Stop a container" },
    { method: "POST", path: "/api/containers/{id}/restart", desc: "Restart a container" },
    { method: "POST", path: "/api/images/pull",             desc: "Pull an image  · body: {image, tag?}" },
    { method: "POST", path: "/api/compose/{name}/up",       desc: "Start a compose project" },
    { method: "POST", path: "/api/compose/{name}/down",     desc: "Stop a compose project" },
  ]);

  async function loadStatus() {
    try {
      status = await invoke("get_webhook_status_cmd");
      if (status) {
        enabled = status.running;
        port = status.port;
      }
    } catch {}
  }

  async function applyConfig() {
    saving = true;
    try {
      if (enabled) {
        const config: WebhookConfig = { enabled: true, port, api_key: apiKey };
        status = await invoke("start_webhook_server_cmd", { config });
        toast.success(`Webhook API started on port ${port}`);
      } else {
        await invoke("stop_webhook_server_cmd");
        status = await invoke("get_webhook_status_cmd");
        toast.success("Webhook API stopped");
      }
    } catch (e: any) {
      toast.error(`Failed: ${e}`);
    } finally {
      saving = false;
    }
  }

  function generateApiKey() {
    const chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    apiKey = Array.from({ length: 32 }, () => chars[Math.floor(Math.random() * chars.length)]).join("");
  }

  function copyToClipboard(text: string, label: string) {
    navigator.clipboard.writeText(text);
    toast.success(`${label} copied`);
  }

  function methodColor(m: string) {
    return m === "GET" ? "text-green-500" : "text-blue-500";
  }

  onMount(loadStatus);
</script>

<Card.Root>
  <Card.Header>
    <Card.Title class="flex items-center gap-2">
      <Webhook class="h-5 w-5" />
      Webhook / REST API
      {#if status?.running}
        <Badge class="bg-green-600 text-white ml-2">Running</Badge>
      {:else}
        <Badge variant="secondary" class="ml-2">Stopped</Badge>
      {/if}
    </Card.Title>
    <Card.Description>
      Expose a local REST API so CI/CD pipelines and scripts can trigger DocSee actions.
    </Card.Description>
  </Card.Header>
  <Card.Content class="space-y-5">
    <div class="flex items-center justify-between">
      <div>
        <Label class="text-base font-medium">Enable Webhook API</Label>
        <p class="text-sm text-muted-foreground">Starts a local HTTP server on save</p>
      </div>
      <Switch bind:checked={enabled} />
    </div>

    {#if enabled}
      <div class="grid grid-cols-2 gap-4">
        <div class="space-y-2">
          <Label>Port</Label>
          <Input type="number" min={1024} max={65535} bind:value={port} />
        </div>
        <div class="space-y-2">
          <Label>API Key <span class="text-muted-foreground text-xs">(optional)</span></Label>
          <div class="flex gap-2">
            <Input type="text" bind:value={apiKey} placeholder="Leave blank to disable auth" class="font-mono text-xs" />
            <Button variant="outline" size="sm" onclick={generateApiKey} title="Generate random key">
              <RefreshCw class="h-4 w-4" />
            </Button>
          </div>
          <p class="text-xs text-muted-foreground">Sent as <code class="bg-muted px-1 rounded">X-API-Key</code> header</p>
        </div>
      </div>
    {/if}

    <Button onclick={applyConfig} disabled={saving}>
      {saving ? "Applying..." : enabled ? "Start API" : "Stop API"}
    </Button>

    {#if status?.running}
      <div class="space-y-2 pt-2 border-t">
        <div class="flex items-center gap-2">
          <Label class="text-sm font-medium">Base URL</Label>
          <code class="flex-1 bg-muted px-2 py-1 rounded text-xs font-mono">{baseUrl}</code>
          <Button variant="ghost" size="icon" class="h-7 w-7" onclick={() => copyToClipboard(baseUrl, "URL")}>
            <Copy class="h-3.5 w-3.5" />
          </Button>
        </div>
        <div class="space-y-1">
          <Label class="text-sm font-medium">Endpoints</Label>
          <div class="bg-muted rounded-md divide-y text-xs font-mono">
            {#each endpoints as ep}
              <div class="flex items-center gap-2 px-3 py-1.5">
                <span class="w-12 font-bold {methodColor(ep.method)}">{ep.method}</span>
                <span class="flex-1">{ep.path}</span>
                <span class="text-muted-foreground text-right hidden sm:block">{ep.desc}</span>
              </div>
            {/each}
          </div>
        </div>
        {#if apiKey}
          <div class="flex items-center gap-2 pt-1">
            <Terminal class="h-4 w-4 text-muted-foreground flex-shrink-0" />
            <code class="text-xs bg-muted px-2 py-1 rounded flex-1 overflow-x-auto">
              curl -X POST {baseUrl}/api/containers/MY_ID/restart -H "X-API-Key: {apiKey}"
            </code>
            <Button variant="ghost" size="icon" class="h-7 w-7 flex-shrink-0"
              onclick={() => copyToClipboard(`curl -X POST ${baseUrl}/api/containers/MY_ID/restart -H "X-API-Key: ${apiKey}"`, "curl example")}>
              <Copy class="h-3.5 w-3.5" />
            </Button>
          </div>
        {/if}
      </div>
    {/if}
  </Card.Content>
</Card.Root>
