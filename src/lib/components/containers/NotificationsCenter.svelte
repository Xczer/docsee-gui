<script lang="ts">
	import {
		Bell,
		BellOff,
		CheckCheck,
		Trash2,
		AlertCircle,
		AlertTriangle,
		Info,
		CheckCircle2,
		X,
		ExternalLink,
	} from "lucide-svelte";
	import { Button } from "$lib/components/ui/button";
	import { Badge } from "$lib/components/ui/badge";
	import * as Sheet from "$lib/components/ui/sheet";
	import * as Tabs from "$lib/components/ui/tabs";
	import { ScrollArea } from "$lib/components/ui/scroll-area";
	import { Separator } from "$lib/components/ui/separator";
	import { notificationsStore } from "$lib/stores/notifications.svelte";
	import type { Notification } from "$lib/types/notification";
	import { goto } from "$app/navigation";

	interface Props {
		open: boolean;
		onOpenChange: (open: boolean) => void;
	}

	const { open, onOpenChange }: Props = $props();

	let activeTab = $state("all");

	const allNotifications = $derived(notificationsStore.notifications);
	const unreadCount = $derived(notificationsStore.unreadCount);

	const filteredNotifications = $derived(() => {
		switch (activeTab) {
			case "unread":
				return allNotifications.filter((n) => !n.read);
			case "errors":
				return allNotifications.filter(
					(n) => n.severity === "error" || n.severity === "warning",
				);
			default:
				return allNotifications;
		}
	});

	function getSeverityIcon(severity: Notification["severity"]) {
		switch (severity) {
			case "error":
				return AlertCircle;
			case "warning":
				return AlertTriangle;
			case "success":
				return CheckCircle2;
			case "info":
			default:
				return Info;
		}
	}

	function getSeverityColor(severity: Notification["severity"]): string {
		switch (severity) {
			case "error":
				return "text-red-500";
			case "warning":
				return "text-yellow-500";
			case "success":
				return "text-green-500";
			case "info":
			default:
				return "text-blue-500";
		}
	}

	function getSeverityBadgeVariant(
		severity: Notification["severity"],
	): "default" | "secondary" | "destructive" | "outline" {
		switch (severity) {
			case "error":
				return "destructive";
			case "warning":
				return "outline";
			case "success":
				return "default";
			case "info":
			default:
				return "secondary";
		}
	}

	function formatRelativeTime(timestamp: number): string {
		const now = Date.now();
		const diff = now - timestamp;

		const seconds = Math.floor(diff / 1000);
		if (seconds < 60) return "just now";

		const minutes = Math.floor(seconds / 60);
		if (minutes < 60) return `${minutes}m ago`;

		const hours = Math.floor(minutes / 60);
		if (hours < 24) return `${hours}h ago`;

		const days = Math.floor(hours / 24);
		if (days < 7) return `${days}d ago`;

		return new Date(timestamp).toLocaleDateString();
	}

	function handleNotificationClick(notification: Notification) {
		if (!notification.read) {
			notificationsStore.markAsRead(notification.id);
		}
		if (notification.actionUrl) {
			goto(notification.actionUrl);
			onOpenChange(false);
		}
	}
</script>

<Sheet.Root {open} {onOpenChange}>
	<Sheet.Content side="right" class="w-full sm:max-w-md flex flex-col">
		<Sheet.Header class="flex-shrink-0">
			<div class="flex items-center justify-between">
				<div class="space-y-1">
					<Sheet.Title class="flex items-center gap-2">
						<Bell class="h-5 w-5" />
						Notifications
						{#if unreadCount > 0}
							<Badge variant="destructive" class="text-xs">
								{unreadCount}
							</Badge>
						{/if}
					</Sheet.Title>
					<Sheet.Description>
						Stay updated on container events and system alerts
					</Sheet.Description>
				</div>
			</div>

			<div class="flex items-center gap-2 pt-2">
				<Button
					variant="outline"
					size="sm"
					onclick={() => notificationsStore.markAllAsRead()}
					disabled={unreadCount === 0}
				>
					<CheckCheck class="mr-2 h-4 w-4" />
					Mark all read
				</Button>
				<Button
					variant="outline"
					size="sm"
					onclick={() => notificationsStore.clearAll()}
					disabled={allNotifications.length === 0}
				>
					<Trash2 class="mr-2 h-4 w-4" />
					Clear all
				</Button>
			</div>
		</Sheet.Header>

		<div class="mt-4 flex-shrink-0">
			<Tabs.Root bind:value={activeTab}>
				<Tabs.List class="w-full">
					<Tabs.Trigger value="all" class="flex-1">
						All
						{#if allNotifications.length > 0}
							<span class="ml-1 text-xs text-muted-foreground">
								({allNotifications.length})
							</span>
						{/if}
					</Tabs.Trigger>
					<Tabs.Trigger value="unread" class="flex-1">
						Unread
						{#if unreadCount > 0}
							<span class="ml-1 text-xs text-muted-foreground">
								({unreadCount})
							</span>
						{/if}
					</Tabs.Trigger>
					<Tabs.Trigger value="errors" class="flex-1">
						Errors
					</Tabs.Trigger>
				</Tabs.List>
			</Tabs.Root>
		</div>

		<div class="flex-1 mt-4 min-h-0">
			<ScrollArea class="h-full">
				<div class="space-y-1 pr-4">
					{#if filteredNotifications().length === 0}
						<div
							class="flex flex-col items-center justify-center py-16 text-center"
						>
							<BellOff class="mb-4 h-12 w-12 text-muted-foreground/40" />
							<h3 class="mb-1 text-sm font-medium">No notifications</h3>
							<p class="text-xs text-muted-foreground">
								{#if activeTab === "unread"}
									All caught up! No unread notifications.
								{:else if activeTab === "errors"}
									No errors or warnings to show.
								{:else}
									Notifications will appear here when events occur.
								{/if}
							</p>
						</div>
					{:else}
						{#each filteredNotifications() as notification (notification.id)}
							{@const SeverityIcon = getSeverityIcon(notification.severity)}
							<button
								class="w-full text-left rounded-lg p-3 transition-colors hover:bg-muted/50 {notification.read
									? 'opacity-70'
									: 'bg-muted/30'}"
								onclick={() => handleNotificationClick(notification)}
							>
								<div class="flex items-start gap-3">
									<div class="flex-shrink-0 mt-0.5">
										<SeverityIcon
											class="h-4 w-4 {getSeverityColor(notification.severity)}"
										/>
									</div>

									<div class="flex-1 min-w-0">
										<div class="flex items-center gap-2">
											<span
												class="text-sm font-medium truncate {notification.read
													? 'text-muted-foreground'
													: 'text-foreground'}"
											>
												{notification.title}
											</span>
											{#if !notification.read}
												<span
													class="h-2 w-2 rounded-full bg-blue-500 flex-shrink-0"
												></span>
											{/if}
										</div>

										<p
											class="text-xs text-muted-foreground mt-0.5 line-clamp-2"
										>
											{notification.message}
										</p>

										<div
											class="flex items-center gap-2 mt-1.5 text-xs text-muted-foreground"
										>
											<Badge
												variant={getSeverityBadgeVariant(
													notification.severity,
												)}
												class="text-[10px] px-1.5 py-0"
											>
												{notification.source}
											</Badge>
											<span>
												{formatRelativeTime(notification.timestamp)}
											</span>
											{#if notification.actionUrl}
												<ExternalLink class="h-3 w-3" />
											{/if}
										</div>
									</div>

									<Button
										variant="ghost"
										size="icon"
										class="h-6 w-6 flex-shrink-0 opacity-0 group-hover:opacity-100 hover:opacity-100"
										onclick={(e: MouseEvent) => {
											e.stopPropagation();
											notificationsStore.removeNotification(notification.id);
										}}
									>
										<X class="h-3 w-3" />
									</Button>
								</div>
							</button>
						{/each}
					{/if}
				</div>
			</ScrollArea>
		</div>
	</Sheet.Content>
</Sheet.Root>
