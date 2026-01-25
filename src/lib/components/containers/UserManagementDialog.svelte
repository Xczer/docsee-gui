<script lang="ts">
  import {
    Users,
    UserPlus,
    Shield,
    ShieldCheck,
    Eye,
    Trash2,
    Crown,
    AlertTriangle,
  } from "lucide-svelte";

  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Badge } from "$lib/components/ui/badge";
  import { Switch } from "$lib/components/ui/switch";
  import * as Select from "$lib/components/ui/select";
  import { Separator } from "$lib/components/ui/separator";
  import { ScrollArea } from "$lib/components/ui/scroll-area";

  import {
    authStore,
    ROLE_LABELS,
    ROLE_DESCRIPTIONS,
    type Role,
    type User,
  } from "$lib/stores/auth.svelte";
  import { toast } from "svelte-sonner";

  interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }

  let { open, onOpenChange }: Props = $props();

  let newUsername = $state("");
  let newDisplayName = $state("");
  let newRole = $state<Role>("operator");
  let showAddForm = $state(false);
  let confirmDisableAuth = $state(false);
  let editingUserId = $state<string | null>(null);
  let editRole = $state<Role>("viewer");

  const isAdmin = $derived(
    !authStore.isAuthEnabled || authStore.currentUser?.role === "admin",
  );
  const canAddUser = $derived(
    newUsername.trim().length > 0 && newDisplayName.trim().length > 0,
  );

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

  function handleAddUser() {
    if (!canAddUser) return;
    try {
      authStore.addUser(
        newUsername.trim(),
        newDisplayName.trim(),
        newRole,
      );
      toast.success(`User "${newUsername.trim()}" created`);
      newUsername = "";
      newDisplayName = "";
      newRole = "operator";
      showAddForm = false;
    } catch (err: any) {
      toast.error(err?.message || "Failed to create user");
    }
  }

  function handleRemoveUser(user: User) {
    try {
      authStore.removeUser(user.id);
      toast.success(`User "${user.username}" removed`);
    } catch (err: any) {
      toast.error(err?.message || "Failed to remove user");
    }
  }

  function startEditRole(user: User) {
    editingUserId = user.id;
    editRole = user.role;
  }

  function saveEditRole(userId: string) {
    authStore.updateUserRole(userId, editRole);
    editingUserId = null;
    toast.success("Role updated");
  }

  function cancelEditRole() {
    editingUserId = null;
  }

  function handleToggleAuth(checked: boolean) {
    if (checked) {
      authStore.enableAuth();
      toast.success(
        "Access control enabled. A default admin user was created if none existed.",
      );
      confirmDisableAuth = false;
    } else {
      if (!confirmDisableAuth) {
        confirmDisableAuth = true;
        return;
      }
      authStore.disableAuth();
      toast.success("Access control disabled. All users have full access.");
      confirmDisableAuth = false;
    }
  }

  function handleCancelDisable() {
    confirmDisableAuth = false;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && canAddUser) {
      handleAddUser();
    }
  }
</script>

<Dialog.Root
  {open}
  onOpenChange={(value) => {
    confirmDisableAuth = false;
    showAddForm = false;
    editingUserId = null;
    onOpenChange(value);
  }}
>
  <Dialog.Content class="sm:max-w-[600px]">
    <Dialog.Header>
      <Dialog.Title class="flex items-center gap-2">
        <Users class="h-5 w-5" />
        User Management
      </Dialog.Title>
      <Dialog.Description>
        Manage local users and role-based access control for DocSee.
      </Dialog.Description>
    </Dialog.Header>

    <div class="space-y-4 py-2">
      <!-- Auth enable/disable toggle -->
      <div class="flex items-center justify-between rounded-lg border p-4">
        <div class="space-y-0.5">
          <Label class="text-base font-medium">Access Control</Label>
          <p class="text-sm text-muted-foreground">
            {#if authStore.isAuthEnabled}
              Users must select their identity to use DocSee.
            {:else}
              Disabled — all users have full access.
            {/if}
          </p>
        </div>
        <Switch
          checked={authStore.isAuthEnabled}
          onCheckedChange={handleToggleAuth}
        />
      </div>

      {#if confirmDisableAuth}
        <div
          class="rounded-md border border-destructive/30 bg-destructive/10 p-3"
        >
          <div class="flex items-start gap-2">
            <AlertTriangle class="mt-0.5 h-4 w-4 text-destructive" />
            <div class="flex-1">
              <p class="text-sm font-medium text-destructive">
                Disable access control?
              </p>
              <p class="text-sm text-muted-foreground">
                All users will have full admin access. User accounts will be
                preserved for re-enabling later.
              </p>
              <div class="mt-2 flex gap-2">
                <Button
                  variant="destructive"
                  size="sm"
                  onclick={() => handleToggleAuth(false)}
                >
                  Confirm Disable
                </Button>
                <Button
                  variant="outline"
                  size="sm"
                  onclick={handleCancelDisable}
                >
                  Cancel
                </Button>
              </div>
            </div>
          </div>
        </div>
      {/if}

      <Separator />

      <!-- Current user indicator -->
      {#if authStore.isAuthEnabled && authStore.currentUser}
        <div class="flex items-center gap-2 rounded-lg bg-muted/50 p-3">
          <Crown class="h-4 w-4 text-primary" />
          <span class="text-sm">
            Logged in as
            <strong>{authStore.currentUser.displayName}</strong>
          </span>
          <Badge variant={getRoleVariant(authStore.currentUser.role)}>
            {ROLE_LABELS[authStore.currentUser.role]}
          </Badge>
        </div>
      {/if}

      <!-- Users list -->
      <div class="space-y-2">
        <div class="flex items-center justify-between">
          <Label class="text-base font-medium">
            Users ({authStore.users.length})
          </Label>
          {#if isAdmin}
            <Button
              variant="outline"
              size="sm"
              onclick={() => (showAddForm = !showAddForm)}
            >
              <UserPlus class="mr-2 h-4 w-4" />
              Add User
            </Button>
          {/if}
        </div>

        <!-- Add user form -->
        {#if showAddForm && isAdmin}
          <div class="space-y-3 rounded-lg border p-4">
            <div class="grid grid-cols-2 gap-3">
              <div class="space-y-1">
                <Label for="new-username">Username</Label>
                <Input
                  id="new-username"
                  placeholder="e.g. john"
                  bind:value={newUsername}
                  onkeydown={handleKeydown}
                />
              </div>
              <div class="space-y-1">
                <Label for="new-display-name">Display Name</Label>
                <Input
                  id="new-display-name"
                  placeholder="e.g. John Doe"
                  bind:value={newDisplayName}
                  onkeydown={handleKeydown}
                />
              </div>
            </div>
            <div class="space-y-1">
              <Label for="new-role">Role</Label>
              <Select.Root type="single" bind:value={newRole}>
                <Select.Trigger class="w-full">
                  <span>{ROLE_LABELS[newRole]}</span>
                </Select.Trigger>
                <Select.Content>
                  <Select.Item value="admin">
                    Administrator — full access
                  </Select.Item>
                  <Select.Item value="operator">
                    Operator — manage resources, no user management
                  </Select.Item>
                  <Select.Item value="viewer">
                    Viewer — read-only access
                  </Select.Item>
                </Select.Content>
              </Select.Root>
            </div>
            <div class="flex justify-end gap-2">
              <Button
                variant="outline"
                size="sm"
                onclick={() => (showAddForm = false)}
              >
                Cancel
              </Button>
              <Button size="sm" disabled={!canAddUser} onclick={handleAddUser}>
                <UserPlus class="mr-2 h-4 w-4" />
                Create User
              </Button>
            </div>
          </div>
        {/if}

        <!-- User list -->
        <ScrollArea class="max-h-[300px]">
          <div class="space-y-2">
            {#each authStore.users as user (user.id)}
              {@const isSelf = authStore.currentUser?.id === user.id}
              {@const isEditingThis = editingUserId === user.id}
              <div
                class="flex items-center justify-between rounded-lg border p-3 {isSelf
                  ? 'border-primary/30 bg-primary/5'
                  : ''}"
              >
                <div class="flex items-center gap-3">
                  <div
                    class="flex h-9 w-9 items-center justify-center rounded-full bg-muted text-sm font-medium uppercase"
                  >
                    {user.displayName.charAt(0)}
                  </div>
                  <div>
                    <div class="flex items-center gap-2">
                      <span class="text-sm font-medium">
                        {user.displayName}
                      </span>
                      {#if isSelf}
                        <Badge variant="outline" class="text-xs">You</Badge>
                      {/if}
                    </div>
                    <p class="text-xs text-muted-foreground">
                      @{user.username}
                      {#if user.lastLogin}
                        &middot; Last login {new Date(user.lastLogin).toLocaleDateString()}
                      {/if}
                    </p>
                  </div>
                </div>

                <div class="flex items-center gap-2">
                  {#if isEditingThis && isAdmin}
                    <Select.Root type="single" bind:value={editRole}>
                      <Select.Trigger class="w-[140px]">
                        <span>{ROLE_LABELS[editRole]}</span>
                      </Select.Trigger>
                      <Select.Content>
                        <Select.Item value="admin">Administrator</Select.Item>
                        <Select.Item value="operator">Operator</Select.Item>
                        <Select.Item value="viewer">Viewer</Select.Item>
                      </Select.Content>
                    </Select.Root>
                    <Button
                      variant="outline"
                      size="sm"
                      onclick={() => saveEditRole(user.id)}
                    >
                      Save
                    </Button>
                    <Button
                      variant="ghost"
                      size="sm"
                      onclick={cancelEditRole}
                    >
                      Cancel
                    </Button>
                  {:else}
                    <Badge variant={getRoleVariant(user.role)}>
                      {#if user.role === "admin"}
                        <ShieldCheck class="mr-1 h-3 w-3" />
                      {:else if user.role === "operator"}
                        <Shield class="mr-1 h-3 w-3" />
                      {:else}
                        <Eye class="mr-1 h-3 w-3" />
                      {/if}
                      {ROLE_LABELS[user.role]}
                    </Badge>
                    {#if isAdmin}
                      <Button
                        variant="ghost"
                        size="sm"
                        class="h-8 px-2"
                        onclick={() => startEditRole(user)}
                      >
                        Edit
                      </Button>
                      {#if !isSelf}
                        <Button
                          variant="ghost"
                          size="sm"
                          class="h-8 px-2 text-destructive hover:text-destructive"
                          onclick={() => handleRemoveUser(user)}
                        >
                          <Trash2 class="h-4 w-4" />
                        </Button>
                      {/if}
                    {/if}
                  {/if}
                </div>
              </div>
            {/each}

            {#if authStore.users.length === 0}
              <div class="py-8 text-center text-sm text-muted-foreground">
                No users configured. Enable access control to create the first
                admin user.
              </div>
            {/if}
          </div>
        </ScrollArea>
      </div>

      <Separator />

      <!-- Role reference -->
      <div class="space-y-2">
        <Label class="text-base font-medium">Role Reference</Label>
        <div class="grid gap-2">
          {#each (["admin", "operator", "viewer"] as const) as role}
            <div class="rounded-lg border p-3">
              <div class="flex items-center gap-2">
                <Badge variant={getRoleVariant(role)}>
                  {ROLE_LABELS[role]}
                </Badge>
              </div>
              <p class="mt-1 text-xs text-muted-foreground">
                {ROLE_DESCRIPTIONS[role]}
              </p>
            </div>
          {/each}
        </div>
      </div>
    </div>

    <Dialog.Footer>
      <Button variant="outline" onclick={() => onOpenChange(false)}>
        Close
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
