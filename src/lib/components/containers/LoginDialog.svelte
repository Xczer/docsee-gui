<script lang="ts">
  import {
    LogIn,
    User,
    ShieldCheck,
    Shield,
    Eye,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Label } from "$lib/components/ui/label";
  import { Badge } from "$lib/components/ui/badge";
  import * as Select from "$lib/components/ui/select";
  import { ScrollArea } from "$lib/components/ui/scroll-area";

  import { authStore, ROLE_LABELS, type Role } from "$lib/stores/auth.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  let selectedUsername = $state("");
  let loginError = $state<string | null>(null);

  const users = $derived(authStore.users);
  const canLogin = $derived(selectedUsername.length > 0);

  function getRoleVariant(
    role: Role,
  ): "default" | "secondary" | "outline" | "destructive" {
    switch (role) {
      case "admin":
        return "default";
      case "operator":
        return "secondary";
      case "viewer":
        return "outline";
    }
  }

  function getRoleIcon(role: Role) {
    switch (role) {
      case "admin":
        return ShieldCheck;
      case "operator":
        return Shield;
      case "viewer":
        return Eye;
    }
  }

  function handleLogin() {
    if (!canLogin) return;
    loginError = null;

    const success = authStore.login(selectedUsername);
    if (success) {
      toast.success(`Welcome back, ${authStore.currentUser?.displayName}!`);
      selectedUsername = "";
      onOpenChange(false);
    } else {
      loginError = "User not found. Please select a valid user.";
    }
  }

  function handleUserClick(username: string) {
    selectedUsername = username;
  }

  function handleUserDblClick(username: string) {
    selectedUsername = username;
    handleLogin();
  }
</script>

<Dialog.Root
  {open}
  onOpenChange={(value) => {
    // cant dismiss this if login is mandatory
    if (!value && authStore.needsLogin) return;
    loginError = null;
    onOpenChange(value);
  }}
>
  <Dialog.Content
    class="sm:max-w-[420px]"
    onInteractOutside={(e) => {
      if (authStore.needsLogin) e.preventDefault();
    }}
    onEscapeKeydown={(e) => {
      if (authStore.needsLogin) e.preventDefault();
    }}
  >
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <LogIn class="h-5 w-5" />
        Sign In to DocSee
      </Dialog.Title>
      <Dialog.Description>
        Select your user account to continue. This is a local-only identity
        system with no passwords required.
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-4">
      {#if users.length === 0}
        <div class="py-8 text-center text-sm text-muted-foreground">
          No users configured. Please contact an administrator.
        </div>
      {:else}
        <!-- User selector: show as clickable cards for a nicer UX -->
        <div class="space-y-2">
          <Label>Select User</Label>
          <ScrollArea class="max-h-[240px]">
            <div class="space-y-2">
              {#each users as user (user.id)}
                {@const isSelected = selectedUsername === user.username}
                <button
                  type="button"
                  class="flex w-full items-center gap-3 rounded-lg border p-3 text-left transition-colors hover:bg-muted/50 {isSelected
                    ? 'border-primary bg-primary/5 ring-1 ring-primary'
                    : 'border-border'}"
                  onclick={() => handleUserClick(user.username)}
                  ondblclick={() => handleUserDblClick(user.username)}
                >
                  <div
                    class="flex h-10 w-10 items-center justify-center rounded-full bg-muted text-sm font-semibold uppercase {isSelected
                      ? 'bg-primary/20 text-primary'
                      : ''}"
                  >
                    {user.displayName.charAt(0)}
                  </div>
                  <div class="flex-1">
                    <div class="flex items-center gap-2">
                      <span class="text-sm font-medium">
                        {user.displayName}
                      </span>
                      <Badge variant={getRoleVariant(user.role)} class="text-xs">
                        {ROLE_LABELS[user.role]}
                      </Badge>
                    </div>
                    <p class="text-xs text-muted-foreground">
                      @{user.username}
                    </p>
                  </div>
                  {#if isSelected}
                    <div class="text-primary">
                      <User class="h-5 w-5" />
                    </div>
                  {/if}
                </button>
              {/each}
            </div>
          </ScrollArea>
        </div>

        <!-- Alternative: dropdown selector for many users -->
        {#if users.length > 5}
          <div class="space-y-2">
            <Label>Or search by username</Label>
            <Select.Root
              type="single"
              bind:value={selectedUsername}
            >
              <Select.Trigger class="w-full">
                <span>
                  {#if selectedUsername}
                    {users.find((u) => u.username === selectedUsername)
                      ?.displayName || selectedUsername}
                  {:else}
                    Select a user...
                  {/if}
                </span>
              </Select.Trigger>
              <Select.Content>
                {#each users as user (user.id)}
                  <Select.Item value={user.username}>
                    {user.displayName} (@{user.username}) - {ROLE_LABELS[user.role]}
                  </Select.Item>
                {/each}
              </Select.Content>
            </Select.Root>
          </div>
        {/if}
      {/if}

      {#if loginError}
        <div
          class="rounded-md border border-destructive/20 bg-destructive/10 p-3"
        >
          <p class="text-sm text-destructive">{loginError}</p>
        </div>
      {/if}
    </div>

    <Dialog.Footer>
      <Button disabled={!canLogin} onclick={handleLogin} class="w-full">
        <LogIn class="mr-2 h-4 w-4" />
        Sign In
        {#if selectedUsername}
          as {users.find((u) => u.username === selectedUsername)?.displayName ||
            selectedUsername}
        {/if}
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
