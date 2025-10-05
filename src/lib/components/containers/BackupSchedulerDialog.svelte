<script lang="ts">
  import { onDestroy } from "svelte";
  import {
    Clock,
    Plus,
    Trash2,
    Play,
    RefreshCw,
    HardDrive,
    FolderOutput,
    Calendar,
    CheckCircle2,
    XCircle,
    AlertCircle,
    Database,
    History,
  } from "lucide-svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Switch } from "$lib/components/ui/switch";
  import { Separator } from "$lib/components/ui/separator";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Card from "$lib/components/ui/card";
  import * as Select from "$lib/components/ui/select";
  import * as Table from "$lib/components/ui/table";
  import * as Alert from "$lib/components/ui/alert";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { toast } from "svelte-sonner";
  import {
    backupSchedulerStore,
    type BackupSchedule,
  } from "$lib/stores/backup-scheduler.svelte";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { open, onOpenChange }: Props = $props();

  // add-schedule form fields
  let showAddForm = $state(false);
  let showLogs = $state(false);
  let selectedLogScheduleId = $state<string | null>(null);
  let newVolumeName = $state("");
  let newOutputDir = $state("");
  let newFrequency = $state<"daily" | "weekly" | "monthly">("daily");
  let newDayOfWeek = $state(0);
  let newHour = $state(2); // 2am, off-peak hour
  let newMaxBackups = $state(5);

  let availableVolumes = $state<string[]>([]);
  let isLoadingVolumes = $state(false);

  const schedules = $derived(backupSchedulerStore.schedules);
  const isRunning = $derived(backupSchedulerStore.isRunning);

  const frequencyOptions = [
    { value: "daily", label: "Daily" },
    { value: "weekly", label: "Weekly" },
    { value: "monthly", label: "Monthly" },
  ];

  const dayOptions = [
    { value: "0", label: "Sunday" },
    { value: "1", label: "Monday" },
    { value: "2", label: "Tuesday" },
    { value: "3", label: "Wednesday" },
    { value: "4", label: "Thursday" },
    { value: "5", label: "Friday" },
    { value: "6", label: "Saturday" },
  ];

  const hourOptions = Array.from({ length: 24 }, (_, i) => ({
    value: String(i),
    label: `${String(i).padStart(2, "0")}:00`,
  }));

  const selectedFrequencyLabel = $derived(
    frequencyOptions.find((o) => o.value === newFrequency)?.label ?? "Daily",
  );

  const selectedDayLabel = $derived(
    dayOptions.find((o) => o.value === String(newDayOfWeek))?.label ?? "Sunday",
  );

  const selectedHourLabel = $derived(
    hourOptions.find((o) => o.value === String(newHour))?.label ?? "02:00",
  );

  const selectedLogs = $derived.by(() => {
    if (!selectedLogScheduleId) return backupSchedulerStore.logs;
    return backupSchedulerStore.getLogsForSchedule(selectedLogScheduleId);
  });

  async function loadVolumes() {
    isLoadingVolumes = true;
    try {
      const volumes: any = await invoke("get_volumes");
      availableVolumes = (volumes || []).map(
        (v: any) => v.name || v.Name || "",
      ).filter((n: string) => n.length > 0);
    } catch {
      availableVolumes = [];
    } finally {
      isLoadingVolumes = false;
    }
  }

  function resetForm() {
    newVolumeName = "";
    newOutputDir = "";
    newFrequency = "daily";
    newDayOfWeek = 0;
    newHour = 2;
    newMaxBackups = 5;
    showAddForm = false;
  }

  function addSchedule() {
    if (!newVolumeName.trim()) {
      toast.error("Please select a volume");
      return;
    }
    if (!newOutputDir.trim()) {
      toast.error("Please specify an output directory");
      return;
    }

    const id = backupSchedulerStore.addSchedule({
      volumeName: newVolumeName.trim(),
      outputDir: newOutputDir.trim(),
      frequency: newFrequency,
      dayOfWeek: newFrequency === "weekly" ? newDayOfWeek : undefined,
      hour: newHour,
      maxBackups: newMaxBackups,
      enabled: true,
    });

    toast.success(`Backup schedule created for "${newVolumeName}"`);
    resetForm();
  }

  function removeSchedule(id: string) {
    backupSchedulerStore.removeSchedule(id);
    toast.info("Backup schedule removed");
  }

  function toggleSchedule(id: string) {
    backupSchedulerStore.toggleSchedule(id);
  }

  async function runNow(id: string) {
    toast.info("Starting backup...");
    await backupSchedulerStore.runBackupNow(id);
    if (backupSchedulerStore.error) {
      toast.error(backupSchedulerStore.error);
    } else {
      toast.success("Backup completed successfully");
    }
  }

  function toggleScheduler() {
    if (isRunning) {
      backupSchedulerStore.stop();
      toast.info("Backup scheduler stopped");
    } else {
      backupSchedulerStore.start();
      toast.success("Backup scheduler started");
    }
  }

  function formatNextRun(timestamp?: number): string {
    if (!timestamp) return "Not scheduled";
    return new Date(timestamp).toLocaleString();
  }

  function formatLastRun(timestamp?: number): string {
    if (!timestamp) return "Never";
    return new Date(timestamp).toLocaleString();
  }

  function formatFrequency(schedule: BackupSchedule): string {
    switch (schedule.frequency) {
      case "daily":
        return `Daily at ${String(schedule.hour).padStart(2, "0")}:00`;
      case "weekly": {
        const day = dayOptions.find((d) => d.value === String(schedule.dayOfWeek))?.label ?? "Sunday";
        return `${day}s at ${String(schedule.hour).padStart(2, "0")}:00`;
      }
      case "monthly":
        return `Monthly (1st) at ${String(schedule.hour).padStart(2, "0")}:00`;
      default:
        return schedule.frequency;
    }
  }

  $effect(() => {
    if (open) {
      loadVolumes();
    }
  });
</script>

<Dialog.Root {open} {onOpenChange}>
  <Dialog.Content class="max-w-3xl max-h-[85vh] flex flex-col">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Database class="h-5 w-5" />
        Backup Scheduler
      </Dialog.Title>
      <Dialog.Description>
        Schedule automatic volume backups with configurable frequency and retention.
      </Dialog.Description>
    </Dialog.Header>

    <div class="flex-1 overflow-y-auto space-y-4 py-4">
      <Card.Root>
        <Card.Content class="p-4">
          <div class="flex items-center justify-between">
            <div class="flex items-center gap-3">
              <Clock class="h-5 w-5 text-muted-foreground" />
              <div>
                <p class="text-sm font-medium">Scheduler</p>
                <p class="text-xs text-muted-foreground">
                  Checks every minute for due backups
                </p>
              </div>
            </div>
            <div class="flex items-center gap-3">
              {#if isRunning}
                <Badge variant="default" class="gap-1">
                  <span class="h-1.5 w-1.5 rounded-full bg-green-400 animate-pulse"></span>
                  Running
                </Badge>
              {:else}
                <Badge variant="secondary">Stopped</Badge>
              {/if}
              <Switch checked={isRunning} onCheckedChange={toggleScheduler} />
            </div>
          </div>
        </Card.Content>
      </Card.Root>

      {#if schedules.length > 0}
        <Card.Root>
          <Card.Header class="pb-3">
            <div class="flex items-center justify-between">
              <Card.Title class="text-sm">Scheduled Backups</Card.Title>
              <div class="flex gap-2">
                <Button
                  variant="outline"
                  size="sm"
                  onclick={() => {
                    showLogs = !showLogs;
                    selectedLogScheduleId = null;
                  }}
                >
                  <History class="mr-2 h-4 w-4" />
                  {showLogs ? "Hide Logs" : "Show Logs"}
                </Button>
                <Button
                  variant="outline"
                  size="sm"
                  onclick={() => {
                    showAddForm = true;
                  }}
                >
                  <Plus class="mr-2 h-4 w-4" />
                  Add
                </Button>
              </div>
            </div>
          </Card.Header>
          <Card.Content class="p-0">
            <Table.Root>
              <Table.Header>
                <Table.Row>
                  <Table.Head class="w-10">On</Table.Head>
                  <Table.Head>Volume</Table.Head>
                  <Table.Head>Frequency</Table.Head>
                  <Table.Head>Last Run</Table.Head>
                  <Table.Head>Next Run</Table.Head>
                  <Table.Head class="text-right">Actions</Table.Head>
                </Table.Row>
              </Table.Header>
              <Table.Body>
                {#each schedules as schedule (schedule.id)}
                  <Table.Row>
                    <Table.Cell>
                      <Switch
                        checked={schedule.enabled}
                        onCheckedChange={() => toggleSchedule(schedule.id)}
                      />
                    </Table.Cell>
                    <Table.Cell>
                      <div>
                        <span class="font-mono text-sm">{schedule.volumeName}</span>
                        <p class="text-xs text-muted-foreground truncate max-w-[200px]" title={schedule.outputDir}>
                          {schedule.outputDir}
                        </p>
                      </div>
                    </Table.Cell>
                    <Table.Cell>
                      <Badge variant="outline" class="text-xs">
                        {formatFrequency(schedule)}
                      </Badge>
                    </Table.Cell>
                    <Table.Cell class="text-xs text-muted-foreground">
                      {formatLastRun(schedule.lastRun)}
                    </Table.Cell>
                    <Table.Cell class="text-xs text-muted-foreground">
                      {#if schedule.enabled}
                        {formatNextRun(schedule.nextRun)}
                      {:else}
                        <span class="text-muted-foreground/50">Disabled</span>
                      {/if}
                    </Table.Cell>
                    <Table.Cell class="text-right">
                      <div class="flex items-center justify-end gap-1">
                        <Button
                          variant="ghost"
                          size="sm"
                          onclick={() => runNow(schedule.id)}
                          disabled={backupSchedulerStore.isExecuting(schedule.id)}
                          title="Run backup now"
                        >
                          {#if backupSchedulerStore.isExecuting(schedule.id)}
                            <RefreshCw class="h-4 w-4 animate-spin" />
                          {:else}
                            <Play class="h-4 w-4" />
                          {/if}
                        </Button>
                        <Button
                          variant="ghost"
                          size="sm"
                          onclick={() => {
                            showLogs = true;
                            selectedLogScheduleId = schedule.id;
                          }}
                          title="View logs"
                        >
                          <History class="h-4 w-4" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="sm"
                          onclick={() => removeSchedule(schedule.id)}
                          title="Remove schedule"
                        >
                          <Trash2 class="h-4 w-4 text-destructive" />
                        </Button>
                      </div>
                    </Table.Cell>
                  </Table.Row>
                {/each}
              </Table.Body>
            </Table.Root>
          </Card.Content>
        </Card.Root>
      {:else if !showAddForm}
        <Card.Root>
          <Card.Content class="p-8 text-center">
            <Database class="mx-auto mb-4 h-12 w-12 text-muted-foreground/50" />
            <h3 class="mb-2 text-lg font-semibold">No backup schedules</h3>
            <p class="text-sm text-muted-foreground mb-4">
              Create a backup schedule to automatically export Docker volumes on a recurring basis.
            </p>
            <Button onclick={() => { showAddForm = true; }}>
              <Plus class="mr-2 h-4 w-4" />
              Create First Schedule
            </Button>
          </Card.Content>
        </Card.Root>
      {/if}

      {#if showLogs}
        <Card.Root>
          <Card.Header class="pb-3">
            <Card.Title class="text-sm flex items-center gap-2">
              <History class="h-4 w-4" />
              Backup History
              {#if selectedLogScheduleId}
                <Badge variant="secondary" class="text-xs">
                  Filtered
                  <button
                    class="ml-1 hover:text-foreground"
                    onclick={() => { selectedLogScheduleId = null; }}
                  >
                    x
                  </button>
                </Badge>
              {/if}
            </Card.Title>
          </Card.Header>
          <Card.Content class="p-0">
            {#if selectedLogs.length === 0}
              <div class="p-6 text-center text-sm text-muted-foreground">
                No backup history available.
              </div>
            {:else}
              <ScrollArea class="max-h-60">
                <div class="space-y-1 p-4">
                  {#each [...selectedLogs].reverse().slice(0, 50) as log (log.timestamp)}
                    <div class="flex items-start gap-2 text-xs py-1 border-b last:border-0">
                      {#if log.success}
                        <CheckCircle2 class="h-3.5 w-3.5 text-green-500 mt-0.5 shrink-0" />
                      {:else}
                        <XCircle class="h-3.5 w-3.5 text-red-500 mt-0.5 shrink-0" />
                      {/if}
                      <div class="flex-1 min-w-0">
                        <div class="flex items-center gap-2">
                          <span class="font-mono text-muted-foreground">
                            {log.volumeName}
                          </span>
                          <span class="text-muted-foreground/50">
                            {new Date(log.timestamp).toLocaleString()}
                          </span>
                        </div>
                        <p class="text-muted-foreground truncate" title={log.message}>
                          {log.message}
                        </p>
                      </div>
                    </div>
                  {/each}
                </div>
              </ScrollArea>
            {/if}
          </Card.Content>
        </Card.Root>
      {/if}

      {#if showAddForm}
        <Card.Root class="border-primary/30">
          <Card.Header class="pb-3">
            <Card.Title class="text-sm flex items-center gap-2">
              <Plus class="h-4 w-4" />
              New Backup Schedule
            </Card.Title>
          </Card.Header>
          <Card.Content class="space-y-4">
            <div class="space-y-2">
              <Label>Volume</Label>
              {#if isLoadingVolumes}
                <div class="flex items-center gap-2 text-sm text-muted-foreground">
                  <RefreshCw class="h-4 w-4 animate-spin" />
                  Loading volumes...
                </div>
              {:else if availableVolumes.length > 0}
                <Select.Root
                  type="single"
                  value={newVolumeName}
                  onValueChange={(v) => { if (v) newVolumeName = v; }}
                >
                  <Select.Trigger class="w-full">
                    <HardDrive class="mr-2 h-4 w-4" />
                    {newVolumeName || "Select a volume..."}
                  </Select.Trigger>
                  <Select.Content>
                    {#each availableVolumes as vol (vol)}
                      <Select.Item value={vol}>{vol}</Select.Item>
                    {/each}
                  </Select.Content>
                </Select.Root>
              {:else}
                <div class="space-y-2">
                  <Input
                    placeholder="Enter volume name manually"
                    bind:value={newVolumeName}
                  />
                  <p class="text-xs text-muted-foreground">
                    No volumes found. Enter the volume name manually.
                  </p>
                </div>
              {/if}
            </div>

            <div class="space-y-2">
              <Label>Output Directory</Label>
              <div class="relative">
                <FolderOutput class="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
                <Input
                  placeholder="/path/to/backups"
                  bind:value={newOutputDir}
                  class="pl-10"
                />
              </div>
              <p class="text-xs text-muted-foreground">
                Backups will be saved as <span class="font-mono">{"{volume}-{timestamp}.tar.gz"}</span>
              </p>
            </div>

            <div class="grid grid-cols-2 gap-4">
              <div class="space-y-2">
                <Label>Frequency</Label>
                <Select.Root
                  type="single"
                  value={newFrequency}
                  onValueChange={(v) => {
                    if (v) newFrequency = v as "daily" | "weekly" | "monthly";
                  }}
                >
                  <Select.Trigger class="w-full">
                    <Calendar class="mr-2 h-4 w-4" />
                    {selectedFrequencyLabel}
                  </Select.Trigger>
                  <Select.Content>
                    {#each frequencyOptions as opt (opt.value)}
                      <Select.Item value={opt.value}>{opt.label}</Select.Item>
                    {/each}
                  </Select.Content>
                </Select.Root>
              </div>

              <div class="space-y-2">
                <Label>Time</Label>
                <Select.Root
                  type="single"
                  value={String(newHour)}
                  onValueChange={(v) => {
                    if (v) newHour = parseInt(v, 10);
                  }}
                >
                  <Select.Trigger class="w-full">
                    <Clock class="mr-2 h-4 w-4" />
                    {selectedHourLabel}
                  </Select.Trigger>
                  <Select.Content>
                    {#each hourOptions as opt (opt.value)}
                      <Select.Item value={opt.value}>{opt.label}</Select.Item>
                    {/each}
                  </Select.Content>
                </Select.Root>
              </div>
            </div>

            {#if newFrequency === "weekly"}
              <div class="space-y-2">
                <Label>Day of Week</Label>
                <Select.Root
                  type="single"
                  value={String(newDayOfWeek)}
                  onValueChange={(v) => {
                    if (v) newDayOfWeek = parseInt(v, 10);
                  }}
                >
                  <Select.Trigger class="w-full">
                    {selectedDayLabel}
                  </Select.Trigger>
                  <Select.Content>
                    {#each dayOptions as opt (opt.value)}
                      <Select.Item value={opt.value}>{opt.label}</Select.Item>
                    {/each}
                  </Select.Content>
                </Select.Root>
              </div>
            {/if}

            <div class="space-y-2">
              <Label>Max Backups (retention)</Label>
              <Input
                type="number"
                min="1"
                max="100"
                bind:value={newMaxBackups}
              />
              <p class="text-xs text-muted-foreground">
                Number of backups to keep. Older backups will be flagged for cleanup.
              </p>
            </div>

            <Separator />

            <div class="flex items-center justify-end gap-2">
              <Button variant="outline" onclick={resetForm}>
                Cancel
              </Button>
              <Button onclick={addSchedule}>
                <Plus class="mr-2 h-4 w-4" />
                Create Schedule
              </Button>
            </div>
          </Card.Content>
        </Card.Root>
      {/if}

      <div class="rounded-lg border border-muted p-3 text-xs text-muted-foreground space-y-1">
        <p class="font-medium">How backup scheduling works:</p>
        <ol class="list-decimal list-inside space-y-0.5 ml-1">
          <li>Schedules are stored locally in your browser</li>
          <li>The scheduler checks every minute for due backups</li>
          <li>Backups use <span class="font-mono">docker run</span> to export volume data as tar.gz</li>
          <li>Files are named with timestamps for easy identification</li>
          <li>Enable the scheduler toggle to start automatic backups</li>
        </ol>
      </div>
    </div>
  </Dialog.Content>
</Dialog.Root>
