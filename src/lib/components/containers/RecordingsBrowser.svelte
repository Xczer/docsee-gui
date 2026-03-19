<!-- Terminal Session Recordings Browser & Player -->
<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Badge } from "$lib/components/ui/badge";
  import {
    listRecordings, getRecording, deleteRecording,
    type RecordingInfo, type RecordingEntry,
  } from "$lib/services/tauri-commands";
  import { Video, Play, Trash2, RefreshCw, StopCircle, SkipBack } from "lucide-svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { open, onOpenChange }: Props = $props();

  let recordings = $state<RecordingInfo[]>([]);
  let loading = $state(false);
  let playing = $state<RecordingInfo | null>(null);
  let playback = $state<RecordingEntry[]>([]);
  let playbackOutput = $state("");
  let playbackTimer = $state<ReturnType<typeof setTimeout> | null>(null);
  let isPlaying = $state(false);
  let playbackIndex = $state(0);

  async function load() {
    loading = true;
    try { recordings = await listRecordings(); }
    catch (e: any) { toast.error(`Failed to load recordings: ${e}`); }
    finally { loading = false; }
  }

  async function startPlay(rec: RecordingInfo) {
    stopPlay();
    playing = rec;
    playbackOutput = "";
    playbackIndex = 0;
    try {
      playback = await getRecording(rec.id);
      isPlaying = true;
      playNext();
    } catch (e: any) {
      toast.error(`Failed to load recording: ${e}`);
    }
  }

  function playNext() {
    if (playbackIndex >= playback.length) {
      isPlaying = false;
      return;
    }
    const entry = playback[playbackIndex];
    const nextEntry = playback[playbackIndex + 1];
    playbackOutput += entry.data;
    playbackIndex++;
    if (nextEntry) {
      const delay = Math.min((nextEntry.timestamp - entry.timestamp) * 1000, 500);
      playbackTimer = setTimeout(playNext, delay);
    } else {
      isPlaying = false;
    }
  }

  function stopPlay() {
    if (playbackTimer) { clearTimeout(playbackTimer); playbackTimer = null; }
    isPlaying = false;
  }

  function resetPlay() {
    stopPlay();
    playbackOutput = "";
    playbackIndex = 0;
    if (playing) {
      isPlaying = true;
      playNext();
    }
  }

  async function handleDelete(rec: RecordingInfo) {
    try {
      await deleteRecording(rec.id);
      toast.success("Recording deleted");
      recordings = recordings.filter(r => r.id !== rec.id);
      if (playing?.id === rec.id) { stopPlay(); playing = null; }
    } catch (e: any) {
      toast.error(`Failed to delete: ${e}`);
    }
  }

  function formatDuration(secs: number) {
    const m = Math.floor(secs / 60);
    const s = Math.floor(secs % 60);
    return `${m}:${s.toString().padStart(2, "0")}`;
  }

  $effect(() => { if (open) load(); });
  $effect(() => { if (!open) { stopPlay(); playing = null; } });
</script>

<Dialog.Root {open} onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-4xl max-h-[85vh] flex flex-col">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Video class="h-5 w-5" />
        Session Recordings
      </Dialog.Title>
      <Dialog.Description>
        Recorded terminal sessions stored as Asciicast v2 (.cast) files.
      </Dialog.Description>
    </Dialog.Header>

    <div class="flex flex-1 gap-4 overflow-hidden min-h-0">
      <!-- Recording list -->
      <div class="w-72 flex-shrink-0 overflow-y-auto border rounded-md">
        {#if loading}
          <div class="flex items-center justify-center h-24 text-muted-foreground gap-2 text-sm">
            <RefreshCw class="h-4 w-4 animate-spin" /> Loading...
          </div>
        {:else if recordings.length === 0}
          <div class="flex flex-col items-center justify-center h-32 text-muted-foreground text-sm gap-1">
            <Video class="h-8 w-8 mb-1 opacity-40" />
            No recordings yet.
            <span class="text-xs">Use the record button in the terminal.</span>
          </div>
        {:else}
          <div class="divide-y">
            {#each recordings as rec}
              <button
                class="w-full text-left px-3 py-2.5 hover:bg-muted/50 transition-colors {playing?.id === rec.id ? 'bg-muted' : ''}"
                onclick={() => startPlay(rec)}
              >
                <div class="font-medium text-sm truncate">{rec.container_name}</div>
                <div class="text-xs text-muted-foreground mt-0.5 flex items-center gap-2">
                  <span>{formatDuration(rec.duration_secs)}</span>
                  <span>·</span>
                  <span>{rec.event_count} events</span>
                </div>
                <div class="text-xs text-muted-foreground">{new Date(rec.created_at).toLocaleString()}</div>
                <div class="flex gap-1 mt-1.5">
                  <Button variant="ghost" size="sm" class="h-6 px-2 text-xs"
                    onclick={(e) => { e.stopPropagation(); startPlay(rec); }}>
                    <Play class="h-3 w-3 mr-1" />Play
                  </Button>
                  <Button variant="ghost" size="sm" class="h-6 px-2 text-xs text-destructive hover:text-destructive"
                    onclick={(e) => { e.stopPropagation(); handleDelete(rec); }}>
                    <Trash2 class="h-3 w-3" />
                  </Button>
                </div>
              </button>
            {/each}
          </div>
        {/if}
      </div>

      <!-- Player panel -->
      <div class="flex-1 flex flex-col min-w-0">
        {#if !playing}
          <div class="flex-1 flex flex-col items-center justify-center text-muted-foreground gap-2">
            <Play class="h-12 w-12 opacity-20" />
            <p class="text-sm">Select a recording to play</p>
          </div>
        {:else}
          <div class="flex items-center gap-2 mb-2">
            <Badge variant="secondary">{playing.container_name}</Badge>
            <span class="text-xs text-muted-foreground">{formatDuration(playing.duration_secs)} · {playing.event_count} events</span>
            <div class="ml-auto flex gap-1">
              <Button variant="outline" size="sm" onclick={resetPlay} disabled={!playing}>
                <SkipBack class="h-4 w-4" />
              </Button>
              {#if isPlaying}
                <Button variant="outline" size="sm" onclick={stopPlay}>
                  <StopCircle class="h-4 w-4 mr-1" />Pause
                </Button>
              {:else}
                <Button variant="outline" size="sm" onclick={() => { isPlaying = true; playNext(); }}>
                  <Play class="h-4 w-4 mr-1" />Resume
                </Button>
              {/if}
            </div>
          </div>
          <div class="flex-1 bg-black text-green-400 font-mono text-xs p-3 rounded-md overflow-y-auto whitespace-pre-wrap min-h-0">
            {playbackOutput || "▌"}</div>
          {#if isPlaying}
            <p class="text-xs text-muted-foreground mt-1">Playing... ({playbackIndex}/{playback.length} events)</p>
          {:else if playbackIndex >= playback.length && playback.length > 0}
            <p class="text-xs text-muted-foreground mt-1">Playback complete</p>
          {/if}
        {/if}
      </div>
    </div>

    <Dialog.Footer>
      <Button variant="ghost" size="sm" onclick={load}>
        <RefreshCw class="h-4 w-4 mr-1" />Refresh
      </Button>
      <Button variant="outline" onclick={() => onOpenChange(false)}>Close</Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
