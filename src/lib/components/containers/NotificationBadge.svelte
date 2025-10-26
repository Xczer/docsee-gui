<script lang="ts">
	import { Bell } from "lucide-svelte";
	import { Button } from "$lib/components/ui/button";
	import { notificationsStore } from "$lib/stores/notifications.svelte";

	interface Props {
		ontoggle: () => void;
	}

	const { ontoggle }: Props = $props();

	const unreadCount = $derived(notificationsStore.unreadCount);
</script>

<Button
	variant="ghost"
	size="icon"
	class="relative h-9 w-9"
	onclick={ontoggle}
	aria-label="Notifications"
>
	<Bell class="h-4 w-4" />
	{#if unreadCount > 0}
		<span
			class="absolute -top-0.5 -right-0.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-destructive px-1 text-[10px] font-bold text-destructive-foreground"
		>
			{unreadCount > 99 ? "99+" : unreadCount}
		</span>
	{/if}
</Button>
