<script>
import "../app.css";
import { goto } from "$app/navigation";
import { page } from "$app/stores";
import {
	AppUpdateChecker,
	KeyboardShortcutsDialog,
	NotificationBadge,
	NotificationsCenter,
	OnboardingWizard,
} from "$lib/components/containers";
import { Button } from "$lib/components/ui/button";
import { initI18n } from "$lib/i18n";
import { getContainers } from "$lib/services/tauri-commands";
import { onboardingStore } from "$lib/stores/onboarding.svelte";
import { listen } from "@tauri-apps/api/event";
import { Container, MoonIcon, SunIcon } from "lucide-svelte";
import { ModeWatcher } from "mode-watcher";
import { mode, toggleMode } from "mode-watcher";
import { onMount } from "svelte";
import { _ } from "svelte-i18n";
import { Toaster, toast } from "svelte-sonner";

initI18n();

const currentMode = $derived(mode.current);

const { children } = $props();

const navItems = [
	{ key: "nav.dashboard", fallback: "Dashboard", href: "/", path: "/" },
	{
		key: "nav.containers",
		fallback: "Containers",
		href: "/containers",
		path: "/containers",
	},
	{ key: "nav.images", fallback: "Images", href: "/images", path: "/images" },
	{
		key: "nav.volumes",
		fallback: "Volumes",
		href: "/volumes",
		path: "/volumes",
	},
	{
		key: "nav.networks",
		fallback: "Networks",
		href: "/networks",
		path: "/networks",
	},
	{
		key: "nav.kubernetes",
		fallback: "Kubernetes",
		href: "/kubernetes",
		path: "/kubernetes",
	},
	{ key: "nav.helm", fallback: "Helm", href: "/helm", path: "/helm" },
	{ key: "nav.swarm", fallback: "Swarm", href: "/swarm", path: "/swarm" },
	{
		key: "nav.settings",
		fallback: "Settings",
		href: "/settings",
		path: "/settings",
	},
];

let shortcutsDialogOpen = $state(false);

let notificationsOpen = $state(false);

let onboardingOpen = $state(!onboardingStore.hasCompleted);

// vim-style "g then key" nav, track whether g was just pressed
let gPrefixActive = $state(false);
/** @type {ReturnType<typeof setTimeout> | undefined} */
let gPrefixTimer;

/** @param {KeyboardEvent} e */
function handleGlobalKeydown(e) {
	const target = /** @type {HTMLElement} */ (e.target);
	const tagName = target?.tagName?.toLowerCase();
	const isEditable =
		tagName === "input" ||
		tagName === "textarea" ||
		tagName === "select" ||
		target?.isContentEditable;

	if (e.key === "Escape" && shortcutsDialogOpen) {
		shortcutsDialogOpen = false;
		return;
	}

	// dont hijack keys while user is typing in a field
	if (isEditable) return;

	if (e.key === "?") {
		e.preventDefault();
		shortcutsDialogOpen = !shortcutsDialogOpen;
		return;
	}

	if (gPrefixActive) {
		gPrefixActive = false;
		clearTimeout(gPrefixTimer);
		const navMap = /** @type {Record<string, string>} */ ({
			d: "/",
			c: "/containers",
			i: "/images",
			v: "/volumes",
			n: "/networks",
			k: "/kubernetes",
			h: "/helm",
			w: "/swarm",
			s: "/settings",
		});
		const dest = navMap[e.key.toLowerCase()];
		if (dest) {
			e.preventDefault();
			goto(dest);
		}
		return;
	}

	if (e.key === "g" && !e.metaKey && !e.ctrlKey) {
		gPrefixActive = true;
		gPrefixTimer = setTimeout(() => {
			gPrefixActive = false;
		}, 1000);
		return;
	}
}

// warn when a container keeps crash-looping
const RESTART_POLL_INTERVAL = 10_000;
const RESTART_WINDOW_MS = 60_000;
const RESTART_THRESHOLD = 3;

/** @type {Map<string, { count: number; timestamps: number[]; alerted: boolean }>} */
const restartTracker = new Map();
/** @type {Map<string, string>} */
let previousStates = new Map();

async function pollForRestarts() {
	try {
		const containers = await getContainers(true);
		const now = Date.now();
		for (const c of containers) {
			const prevState = previousStates.get(c.id);
			if (prevState && prevState !== "running" && c.state === "running") {
				let entry = restartTracker.get(c.id);
				if (!entry) {
					entry = { count: 0, timestamps: [], alerted: false };
					restartTracker.set(c.id, entry);
				}
				entry.timestamps.push(now);
				entry.timestamps = entry.timestamps.filter(
					(t) => now - t <= RESTART_WINDOW_MS,
				);
				entry.count = entry.timestamps.length;
				if (entry.count > RESTART_THRESHOLD && !entry.alerted) {
					entry.alerted = true;
					const name = c.names?.[0]?.replace(/^\//, "") || c.id.slice(0, 12);
					toast.warning(
						`Container "${name}" is in a restart loop (${entry.count} restarts in the last 60s)`,
						{ duration: Number.POSITIVE_INFINITY },
					);
				}
			}
		}
		/** @type {Map<string, string>} */
		const newStates = new Map();
		for (const c of containers) {
			newStates.set(c.id, c.state);
		}
		previousStates = newStates;
		for (const [id, entry] of restartTracker) {
			entry.timestamps = entry.timestamps.filter(
				(t) => now - t <= RESTART_WINDOW_MS,
			);
			entry.count = entry.timestamps.length;
			if (entry.count === 0) {
				restartTracker.delete(id);
			} else if (entry.count <= RESTART_THRESHOLD) {
				entry.alerted = false;
			}
		}
	} catch {
		/* docker probably down, ignore */
	}
}

onMount(() => {
	pollForRestarts();
	const intervalId = setInterval(pollForRestarts, RESTART_POLL_INTERVAL);

	/** @type {(() => void) | undefined} */
	let unlistenTray;
	listen("tray-navigate", (event) => {
		goto(/** @type {string} */ (event.payload));
	}).then((fn) => {
		unlistenTray = fn;
	});

	return () => {
		clearInterval(intervalId);
		restartTracker.clear();
		previousStates = new Map();
		unlistenTray?.();
	};
});

/** @param {string} path */
function isActive(path) {
	if (path === "/") {
		return $page.route.id === "/";
	}
	return $page.route.id?.startsWith(path);
}
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<ModeWatcher />

<div class="min-h-screen bg-background text-foreground custom-scrollbar">
  <!-- a11y skip link -->
  <a
    href="#main-content"
    class="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:z-[100] focus:bg-background focus:px-4 focus:py-2 focus:rounded-md focus:border focus:shadow-md"
  >
    Skip to main content
  </a>

  <header
    class="sticky top-0 z-50 w-full border-b bg-background/95 backdrop-blur supports-[backdrop-filter]:bg-background/60"
  >
    <div class="container mx-auto px-4 sm:px-6 lg:px-8">
      <div class="flex h-16 items-center justify-between">
        <div class="flex items-center space-x-4">
          <a
            href="/"
            class="flex items-center space-x-2 transition-colors hover:text-foreground/80"
          >
            <div
              class="h-8 w-8 rounded-lg bg-primary flex items-center justify-center"
            >
              <!-- <span class="text-sm font-bold text-primary-foreground">D</span> -->
              <Container class="w-5 h-5" />
            </div>
            <span class="text-xl font-bold">DocSee</span>
          </a>
        </div>

        <nav class="hidden md:flex items-center space-x-1">
          {#each navItems as item}
            <a
              href={item.href}
              class="px-3 py-2 rounded-md text-sm font-medium transition-colors
                {isActive(item.path)
                ? 'text-foreground font-semibold relative after:absolute after:bottom-0 after:left-1/2 after:-translate-x-1/2 after:w-2/3 after:h-0.5 after:bg-primary after:rounded-full'
                : 'text-muted-foreground hover:text-foreground hover:bg-muted/50'}"
            >
              {$_(item.key) || item.fallback}
            </a>
          {/each}
        </nav>

        <div class="flex items-center space-x-2">
          <AppUpdateChecker />
          <NotificationBadge ontoggle={() => notificationsOpen = !notificationsOpen} />
          <Button
            onclick={toggleMode}
            variant="ghost"
            size="icon"
            class="h-9 w-9"
            aria-label="Toggle theme"
          >
            <SunIcon
              class="h-4 w-4 rotate-0 scale-100 transition-all dark:-rotate-90 dark:scale-0"
            />
            <MoonIcon
              class="absolute h-4 w-4 rotate-90 scale-0 transition-all dark:rotate-0 dark:scale-100"
            />
            <span class="sr-only">Toggle theme</span>
          </Button>
        </div>
      </div>
    </div>

    <!-- mobile nav -->
    <div class="md:hidden border-t">
      <div class="container mx-auto px-4 sm:px-6 lg:px-8">
        <div class="flex space-x-1 py-2 overflow-x-auto">
          {#each navItems as item}
            <a
              href={item.href}
              class="px-3 py-1.5 rounded-md text-sm font-medium whitespace-nowrap transition-colors
                {isActive(item.path)
                ? 'bg-muted text-foreground'
                : 'text-muted-foreground hover:text-foreground hover:bg-muted/50'}"
            >
              {$_(item.key) || item.fallback}
            </a>
          {/each}
        </div>
      </div>
    </div>
    <div class="h-px bg-gradient-to-r from-transparent via-primary/30 to-transparent"></div>
  </header>

  <main id="main-content" class="flex-1">
    <div class="container mx-auto px-4 sm:px-6 lg:px-8 py-6 sm:py-8 lg:py-10">
      <div class="page-enter">
        {@render children()}
      </div>
    </div>
  </main>

  <div class="h-px bg-gradient-to-r from-transparent via-border to-transparent"></div>
  <footer class="bg-muted/50">
    <div class="container mx-auto px-4 sm:px-6 lg:px-8 py-6">
      <div class="flex flex-col sm:flex-row items-center justify-between gap-4">
        <div class="flex items-center space-x-2 text-sm text-muted-foreground">
          <span>© 2025 DocSee</span>
          <span>•</span>
          <span>Docker Management Made Simple</span>
        </div>
        <div class="flex items-center space-x-4 text-sm text-muted-foreground">
          <a href="https://github.com/Xczer/docsee-gui/wiki" class="hover:text-foreground transition-colors"
            >Documentation</a
          >
          <a href="support@xczer.in" class="hover:text-foreground transition-colors">Support</a
          >
          <a href="https://github.com/Xczer/docsee-gui" class="hover:text-foreground transition-colors">GitHub</a>
        </div>
      </div>
    </div>
  </footer>

  <Toaster
    theme={currentMode}
    position="bottom-right"
    closeButton={true}
    richColors={true}
  />

  <KeyboardShortcutsDialog
    bind:open={shortcutsDialogOpen}
    onOpenChange={(value) => (shortcutsDialogOpen = value)}
  />

  <NotificationsCenter
    open={notificationsOpen}
    onOpenChange={(value) => (notificationsOpen = value)}
  />

  <OnboardingWizard
    open={onboardingOpen}
    onOpenChange={(value) => {
      onboardingOpen = value;
      if (!value) onboardingStore.complete();
    }}
  />
</div>
