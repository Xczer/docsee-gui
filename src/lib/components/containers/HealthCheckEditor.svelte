<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Switch } from "$lib/components/ui/switch";
  import * as Card from "$lib/components/ui/card";
  import { Badge } from "$lib/components/ui/badge";
  import { HeartPulse, Eye, Trash2 } from "lucide-svelte";

  export interface HealthCheckConfig {
    test: string[];
    interval?: number;
    timeout?: number;
    retries?: number;
    start_period?: number;
  }

  interface Props {
    healthcheck?: HealthCheckConfig | null;
    onchange: (config: HealthCheckConfig | null) => void;
  }

  const { healthcheck = null, onchange }: Props = $props();

  let disabled = $state(false);
  let noHealthCheck = $state(false);
  let testCommand = $state("");
  let interval = $state(30);
  let timeout = $state(30);
  let retries = $state(3);
  let startPeriod = $state(0);
  let useCmdShell = $state(true);

  // hydrate local fields from incoming config once we have it
  $effect(() => {
    if (healthcheck) {
      if (healthcheck.test.length > 0 && healthcheck.test[0] === "NONE") {
        noHealthCheck = true;
        disabled = false;
        testCommand = "";
      } else {
        noHealthCheck = false;
        disabled = false;
        if (healthcheck.test.length > 0 && healthcheck.test[0] === "CMD-SHELL") {
          useCmdShell = true;
          testCommand = healthcheck.test.slice(1).join(" ");
        } else if (healthcheck.test.length > 0 && healthcheck.test[0] === "CMD") {
          useCmdShell = false;
          testCommand = healthcheck.test.slice(1).join(" ");
        } else {
          testCommand = healthcheck.test.join(" ");
        }
        interval = healthcheck.interval ?? 30;
        timeout = healthcheck.timeout ?? 30;
        retries = healthcheck.retries ?? 3;
        startPeriod = healthcheck.start_period ?? 0;
      }
    }
  });

  function emitChange() {
    if (noHealthCheck) {
      onchange({ test: ["NONE"] });
      return;
    }
    if (disabled || !testCommand.trim()) {
      onchange(null);
      return;
    }

    const test = useCmdShell
      ? ["CMD-SHELL", testCommand.trim()]
      : ["CMD", ...testCommand.trim().split(/\s+/)];

    onchange({
      test,
      interval,
      timeout,
      retries,
      start_period: startPeriod,
    });
  }

  $effect(() => {
    // touch every field so the effect re-runs when any of them change
    void [disabled, noHealthCheck, testCommand, interval, timeout, retries, startPeriod, useCmdShell];
    emitChange();
  });

  const previewConfig = $derived.by(() => {
    if (noHealthCheck) {
      return { test: ["NONE"] };
    }
    if (disabled || !testCommand.trim()) {
      return null;
    }
    const test = useCmdShell
      ? ["CMD-SHELL", testCommand.trim()]
      : ["CMD", ...testCommand.trim().split(/\s+/)];
    return {
      test,
      interval: `${interval}s`,
      timeout: `${timeout}s`,
      retries,
      start_period: `${startPeriod}s`,
    };
  });
</script>

<Card.Root>
  <Card.Header>
    <Card.Title class="flex items-center gap-2">
      <HeartPulse class="h-5 w-5" />
      Health Check
    </Card.Title>
    <Card.Description>
      Configure container health check command and parameters
    </Card.Description>
  </Card.Header>
  <Card.Content class="space-y-4">
    <!-- Disable / No Health Check toggles -->
    <div class="flex items-center justify-between gap-4">
      <div class="flex items-center gap-3">
        <Switch
          checked={noHealthCheck}
          onCheckedChange={(v) => {
            noHealthCheck = v;
            if (v) disabled = false;
          }}
        />
        <Label class="text-sm">No health check</Label>
      </div>
      {#if !noHealthCheck}
        <div class="flex items-center gap-3">
          <Switch
            checked={disabled}
            onCheckedChange={(v) => {
              disabled = v;
              if (v) noHealthCheck = false;
            }}
          />
          <Label class="text-sm">Disable (inherit from image)</Label>
        </div>
      {/if}
    </div>

    {#if noHealthCheck}
      <div class="rounded-md border border-yellow-200 bg-yellow-50 dark:border-yellow-900 dark:bg-yellow-950/30 p-3">
        <p class="text-sm text-yellow-800 dark:text-yellow-200">
          Health check is explicitly disabled. The container will have no health monitoring.
        </p>
      </div>
    {:else if disabled}
      <div class="rounded-md border border-muted p-3">
        <p class="text-sm text-muted-foreground">
          Health check configuration is disabled. The container will inherit any health check defined in the image.
        </p>
      </div>
    {:else}
      <!-- Test Command -->
      <div class="space-y-2">
        <div class="flex items-center justify-between">
          <Label for="hc-test">Test Command</Label>
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="text-xs px-2 py-0.5 rounded {useCmdShell ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground'}"
              onclick={() => (useCmdShell = true)}
            >
              CMD-SHELL
            </button>
            <button
              type="button"
              class="text-xs px-2 py-0.5 rounded {!useCmdShell ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground'}"
              onclick={() => (useCmdShell = false)}
            >
              CMD
            </button>
          </div>
        </div>
        <Input
          id="hc-test"
          placeholder={useCmdShell ? "curl -f http://localhost/ || exit 1" : "curl -f http://localhost/"}
          bind:value={testCommand}
          class="font-mono text-sm"
        />
        <p class="text-xs text-muted-foreground">
          {#if useCmdShell}
            <Badge variant="outline" class="mr-1 text-xs">CMD-SHELL</Badge> Command is run inside <code class="text-xs">/bin/sh -c</code>. Use shell operators like <code class="text-xs">||</code> and <code class="text-xs">&&</code>.
          {:else}
            <Badge variant="outline" class="mr-1 text-xs">CMD</Badge> Command is executed directly. Arguments are split by whitespace.
          {/if}
        </p>
      </div>

      <!-- Timing Parameters -->
      <div class="grid grid-cols-2 gap-4">
        <div class="space-y-2">
          <Label for="hc-interval">Interval (seconds)</Label>
          <Input
            id="hc-interval"
            type="number"
            min="1"
            bind:value={interval}
          />
          <p class="text-xs text-muted-foreground">Time between checks</p>
        </div>
        <div class="space-y-2">
          <Label for="hc-timeout">Timeout (seconds)</Label>
          <Input
            id="hc-timeout"
            type="number"
            min="1"
            bind:value={timeout}
          />
          <p class="text-xs text-muted-foreground">Max time for a single check</p>
        </div>
        <div class="space-y-2">
          <Label for="hc-retries">Retries</Label>
          <Input
            id="hc-retries"
            type="number"
            min="1"
            bind:value={retries}
          />
          <p class="text-xs text-muted-foreground">Failures before unhealthy</p>
        </div>
        <div class="space-y-2">
          <Label for="hc-start-period">Start Period (seconds)</Label>
          <Input
            id="hc-start-period"
            type="number"
            min="0"
            bind:value={startPeriod}
          />
          <p class="text-xs text-muted-foreground">Grace period on startup</p>
        </div>
      </div>

      <!-- Preview -->
      {#if previewConfig}
        <div class="space-y-2">
          <div class="flex items-center gap-2 text-sm font-medium text-muted-foreground">
            <Eye class="h-4 w-4" />
            Configuration Preview
          </div>
          <pre class="rounded-md bg-muted p-3 text-xs font-mono overflow-x-auto whitespace-pre-wrap">{JSON.stringify(previewConfig, null, 2)}</pre>
        </div>
      {/if}
    {/if}
  </Card.Content>
</Card.Root>
