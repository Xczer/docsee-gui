<script lang="ts">
  import { Upload, Lock, RefreshCw, ChevronDown, ChevronRight, CheckCircle2 } from "lucide-svelte";
  import { Button } from "$lib/components/ui/button";
  import { Badge } from "$lib/components/ui/badge";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Collapsible from "$lib/components/ui/collapsible";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { ScrollArea } from "$lib/components/ui/scroll-area";
  import { Separator } from "$lib/components/ui/separator";
  import { pushImage } from "$lib/services/tauri-commands";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    imageRef: string;
    imageName: string;
  }

  let { open, onOpenChange, imageRef, imageName }: Props = $props();

  // imageRef comes in as name:tag, split it back out
  const parsedName = $derived(() => {
    const parts = imageRef.split(":");
    return parts.length > 1 ? parts.slice(0, -1).join(":") : imageRef;
  });
  const parsedTag = $derived(() => {
    const parts = imageRef.split(":");
    return parts.length > 1 ? parts[parts.length - 1] : "latest";
  });

  let image = $state("");
  let tag = $state("");
  let isPushing = $state(false);
  let pushError = $state<string | null>(null);
  let statusMessages = $state<string[]>([]);
  let pushComplete = $state(false);

  let authOpen = $state(false);
  let username = $state("");
  let password = $state("");
  let serverAddress = $state("");

  const hasAuth = $derived(
    username.trim().length > 0 && password.trim().length > 0
  );
  const effectiveTag = $derived(tag.trim() || "latest");
  const effectiveImage = $derived(image.trim() || parsedName());
  const canPush = $derived(effectiveImage.length > 0 && !isPushing);

  // refill from the image ref every time it opens
  $effect(() => {
    if (open) {
      image = parsedName();
      tag = parsedTag();
      isPushing = false;
      pushError = null;
      statusMessages = [];
      pushComplete = false;
      authOpen = false;
      username = "";
      password = "";
      serverAddress = "";
    }
  });

  async function handlePush() {
    if (!canPush) return;

    try {
      isPushing = true;
      pushError = null;
      statusMessages = [];
      pushComplete = false;

      const auth = hasAuth
        ? {
            username: username.trim(),
            password: password.trim(),
            serveraddress: serverAddress.trim() || "https://index.docker.io/v1/",
          }
        : undefined;

      const messages = await pushImage(effectiveImage, effectiveTag, auth);
      statusMessages = messages;
      pushComplete = true;
      toast.success(`Successfully pushed ${effectiveImage}:${effectiveTag}`);
    } catch (err: any) {
      console.error("Failed to push image:", err);
      pushError = typeof err === "string" ? err : err?.message || "Failed to push image";
      toast.error(`Push failed: ${pushError}`);
    } finally {
      isPushing = false;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && canPush) {
      handlePush();
    }
  }
</script>

<Dialog.Root {open} onOpenChange={(value) => { if (!isPushing) onOpenChange(value); }}>
  <Dialog.Content class="sm:max-w-lg">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Upload class="h-5 w-5" />
        Push Image
      </Dialog.Title>
      <Dialog.Description>
        Push <Badge variant="outline" class="font-mono text-xs">{imageName}</Badge> to a registry
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      <!-- Image Name -->
      <div class="space-y-2">
        <Label for="push-image">Image <span class="text-destructive">*</span></Label>
        <Input
          id="push-image"
          placeholder="e.g. myregistry.io/myimage"
          bind:value={image}
          disabled={isPushing}
          onkeydown={handleKeydown}
        />
        <p class="text-xs text-muted-foreground">
          Full image name including registry prefix if pushing to a private registry
        </p>
      </div>

      <!-- Tag -->
      <div class="space-y-2">
        <Label for="push-tag">Tag</Label>
        <Input
          id="push-tag"
          placeholder="latest"
          bind:value={tag}
          disabled={isPushing}
          onkeydown={handleKeydown}
        />
      </div>

      <!-- Push target preview -->
      {#if effectiveImage}
        <div class="rounded-md bg-muted p-3">
          <p class="text-xs text-muted-foreground mb-1">Will push as:</p>
          <p class="font-mono text-sm font-medium">{effectiveImage}:{effectiveTag}</p>
        </div>
      {/if}

      <!-- Authentication (collapsible) -->
      <Collapsible.Root bind:open={authOpen}>
        <Collapsible.Trigger class="w-full">
          <Button variant="ghost" size="sm" class="w-full justify-start gap-2 px-0">
            {#if authOpen}
              <ChevronDown class="h-4 w-4" />
            {:else}
              <ChevronRight class="h-4 w-4" />
            {/if}
            <Lock class="h-4 w-4" />
            Registry Authentication
            {#if hasAuth}
              <Badge variant="secondary" class="ml-auto text-xs">Configured</Badge>
            {/if}
          </Button>
        </Collapsible.Trigger>
        <Collapsible.Content>
          <div class="space-y-3 pt-2 pl-2 border-l-2 border-muted ml-2">
            <div class="space-y-2">
              <Label for="auth-username">Username</Label>
              <Input
                id="auth-username"
                placeholder="username"
                bind:value={username}
                disabled={isPushing}
              />
            </div>
            <div class="space-y-2">
              <Label for="auth-password">Password</Label>
              <Input
                id="auth-password"
                type="password"
                placeholder="password or access token"
                bind:value={password}
                disabled={isPushing}
              />
            </div>
            <div class="space-y-2">
              <Label for="auth-server">Server Address</Label>
              <Input
                id="auth-server"
                placeholder="https://index.docker.io/v1/"
                bind:value={serverAddress}
                disabled={isPushing}
              />
              <p class="text-xs text-muted-foreground">
                Defaults to Docker Hub if not specified
              </p>
            </div>
          </div>
        </Collapsible.Content>
      </Collapsible.Root>

      <!-- Status messages -->
      {#if statusMessages.length > 0 || pushError}
        <Separator />
        <div class="space-y-2">
          <Label class="flex items-center gap-2">
            {#if pushComplete}
              <CheckCircle2 class="h-4 w-4 text-green-500" />
              Push Complete
            {:else}
              Status
            {/if}
          </Label>
          {#if pushError}
            <div class="rounded-md bg-destructive/10 border border-destructive/20 p-3">
              <p class="text-sm text-destructive">{pushError}</p>
            </div>
          {/if}
          {#if statusMessages.length > 0}
            <ScrollArea class="h-40 rounded-md border">
              <div class="p-3 space-y-1">
                {#each statusMessages as msg}
                  <p class="text-xs font-mono text-muted-foreground">{msg}</p>
                {/each}
              </div>
            </ScrollArea>
          {/if}
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button
        variant="outline"
        onclick={() => { if (!isPushing) onOpenChange(false); }}
        disabled={isPushing}
      >
        {pushComplete ? "Close" : "Cancel"}
      </Button>
      {#if !pushComplete}
        <Button onclick={handlePush} disabled={!canPush}>
          {#if isPushing}
            <RefreshCw class="mr-2 h-4 w-4 animate-spin" />
            Pushing...
          {:else}
            <Upload class="mr-2 h-4 w-4" />
            Push
          {/if}
        </Button>
      {/if}
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
