<script lang="ts">
  import {
    FileText, Save, CheckCircle2, Play, RefreshCw, AlertCircle
  } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Sheet from "$lib/components/ui/sheet";
  import * as Alert from "$lib/components/ui/alert";
  import {
    readComposeFile,
    writeComposeFile,
    validateComposeFile,
    composeUp,
  } from "$lib/services/tauri-commands";
  import { containersStore } from "$lib/stores/containers.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    filePath: string;
    projectName: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  const { filePath, projectName, open, onOpenChange }: Props = $props();

  let content = $state("");
  let isLoading = $state(false);
  let isSaving = $state(false);
  let isValidating = $state(false);
  let isApplying = $state(false);
  let error = $state<string | null>(null);
  let validationResult = $state<{ valid: boolean; message: string } | null>(null);
  let hasChanges = $state(false);
  let originalContent = $state("");

  $effect(() => {
    if (open && filePath) {
      loadFile();
    }
  });

  async function loadFile() {
    isLoading = true;
    error = null;
    validationResult = null;

    try {
      const fileContent = await readComposeFile(filePath);
      content = fileContent;
      originalContent = fileContent;
      hasChanges = false;
    } catch (err: any) {
      error = typeof err === "string" ? err : err.message || "Failed to load file";
    } finally {
      isLoading = false;
    }
  }

  function handleContentChange(e: Event) {
    const target = e.target as HTMLTextAreaElement;
    content = target.value;
    hasChanges = content !== originalContent;
    validationResult = null;
  }

  async function handleSave() {
    isSaving = true;
    error = null;

    try {
      await writeComposeFile(filePath, content);
      originalContent = content;
      hasChanges = false;
      toast.success("Compose file saved");
    } catch (err: any) {
      const msg = typeof err === "string" ? err : err.message || "Save failed";
      toast.error(`Save failed: ${msg}`);
    } finally {
      isSaving = false;
    }
  }

  async function handleValidate() {
    isValidating = true;
    validationResult = null;

    try {
      // validate runs against the file on disk, so flush changes first
      if (hasChanges) {
        await writeComposeFile(filePath, content);
        originalContent = content;
        hasChanges = false;
      }

      const result = await validateComposeFile(filePath);
      validationResult = { valid: true, message: "Compose file is valid" };
      toast.success("Compose file is valid");
    } catch (err: any) {
      const msg = typeof err === "string" ? err : err.message || "Validation failed";
      validationResult = { valid: false, message: msg };
    } finally {
      isValidating = false;
    }
  }

  async function handleApply() {
    isApplying = true;

    try {
      // write to disk before applying
      if (hasChanges) {
        await writeComposeFile(filePath, content);
        originalContent = content;
        hasChanges = false;
      }

      await composeUp(projectName);
      toast.success(`Compose up completed for ${projectName}`);
      await containersStore.loadContainers(true);
    } catch (err: any) {
      const msg = typeof err === "string" ? err : err.message || "Compose up failed";
      toast.error(`Compose up failed: ${msg}`);
    } finally {
      isApplying = false;
    }
  }
</script>

<Sheet.Root {open} {onOpenChange}>
  <Sheet.Content class="sm:max-w-[650px] flex flex-col overflow-hidden">
    <Sheet.Header class="shrink-0">
      <Sheet.Title class="flex items-center gap-2">
        <FileText class="h-5 w-5" />
        Compose Editor
        {#if hasChanges}
          <Badge variant="outline" class="text-orange-600 border-orange-200 text-xs">
            Unsaved
          </Badge>
        {/if}
      </Sheet.Title>
      <Sheet.Description>
        {filePath}
      </Sheet.Description>
    </Sheet.Header>

    <div class="flex-1 flex flex-col gap-3 py-4 min-h-0">
      <div class="flex items-center gap-2 shrink-0">
        <Button
          variant="outline"
          size="sm"
          onclick={handleSave}
          disabled={isSaving || !hasChanges}
        >
          {#if isSaving}
            <RefreshCw class="mr-1 h-3 w-3 animate-spin" />
          {:else}
            <Save class="mr-1 h-3 w-3" />
          {/if}
          Save
        </Button>
        <Button
          variant="outline"
          size="sm"
          onclick={handleValidate}
          disabled={isValidating}
        >
          {#if isValidating}
            <RefreshCw class="mr-1 h-3 w-3 animate-spin" />
          {:else}
            <CheckCircle2 class="mr-1 h-3 w-3" />
          {/if}
          Validate
        </Button>
        <Button
          size="sm"
          onclick={handleApply}
          disabled={isApplying}
        >
          {#if isApplying}
            <RefreshCw class="mr-1 h-3 w-3 animate-spin" />
          {:else}
            <Play class="mr-1 h-3 w-3" />
          {/if}
          Compose Up
        </Button>
      </div>

      {#if validationResult}
        {#if validationResult.valid}
          <Alert.Root class="shrink-0">
            <CheckCircle2 class="h-4 w-4 text-green-600" />
            <Alert.Description class="text-green-600">{validationResult.message}</Alert.Description>
          </Alert.Root>
        {:else}
          <Alert.Root variant="destructive" class="shrink-0">
            <AlertCircle class="h-4 w-4" />
            <Alert.Description class="text-sm whitespace-pre-wrap">{validationResult.message}</Alert.Description>
          </Alert.Root>
        {/if}
      {/if}

      {#if error}
        <Alert.Root variant="destructive" class="shrink-0">
          <AlertCircle class="h-4 w-4" />
          <Alert.Title>Error</Alert.Title>
          <Alert.Description>{error}</Alert.Description>
        </Alert.Root>
      {/if}

      {#if isLoading}
        <div class="flex-1 flex items-center justify-center">
          <RefreshCw class="h-6 w-6 animate-spin text-muted-foreground" />
        </div>
      {:else}
        <textarea
          value={content}
          oninput={handleContentChange}
          class="flex-1 min-h-0 w-full rounded-md border border-input bg-muted/30 px-3 py-2 text-sm font-mono resize-none focus:outline-none focus:ring-2 focus:ring-ring"
          spellcheck="false"
          placeholder="Compose file content..."
        ></textarea>
      {/if}
    </div>
  </Sheet.Content>
</Sheet.Root>
