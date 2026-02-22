<script lang="ts">
import * as Dialog from "$lib/components/ui/dialog";
import { Button } from "$lib/components/ui/button";
import { Badge } from "$lib/components/ui/badge";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "$lib/components/ui/card";
import {
  ArrowLeft,
  ArrowRight,
  CheckCircle,
  Container as ContainerIcon,
  HardDrive,
  Layers,
  Monitor,
  Moon,
  Network,
  Rocket,
  Settings,
  Sun,
  X,
  XCircle,
  RefreshCw,
  Database,
} from "lucide-svelte";
import { onboardingStore } from "$lib/stores/onboarding.svelte";
import { testDockerConnection } from "$lib/services/tauri-commands";
import { mode, setMode } from "mode-watcher";

interface Props {
  open: boolean;
  onOpenChange: (value: boolean) => void;
}

let { open = $bindable(), onOpenChange }: Props = $props();

const TOTAL_STEPS = 5;
let currentStep = $state(0);
let dockerConnected = $state<boolean | null>(null);
let isCheckingDocker = $state(false);
let selectedTheme = $state<"light" | "dark" | "system">("system");

const currentMode = $derived(mode.current);

const stepLabels = [
  "Welcome",
  "Docker Check",
  "Feature Tour",
  "Theme",
  "Done",
];

const features = [
  {
    icon: ContainerIcon,
    title: "Containers",
    description: "Create, start, stop, and manage Docker containers with a clean interface.",
    color: "text-green-600",
    bgColor: "bg-green-500/10",
  },
  {
    icon: HardDrive,
    title: "Images",
    description: "Pull, build, tag, and scan Docker images. Browse registries.",
    color: "text-blue-600",
    bgColor: "bg-blue-500/10",
  },
  {
    icon: Database,
    title: "Volumes",
    description: "Manage persistent data with volume browsing, backup, and restore.",
    color: "text-purple-600",
    bgColor: "bg-purple-500/10",
  },
  {
    icon: Network,
    title: "Networks",
    description: "Create and inspect Docker networks. Connect and disconnect containers.",
    color: "text-orange-600",
    bgColor: "bg-orange-500/10",
  },
  {
    icon: Layers,
    title: "Compose",
    description: "Manage multi-container applications with Docker Compose support.",
    color: "text-cyan-600",
    bgColor: "bg-cyan-500/10",
  },
  {
    icon: Settings,
    title: "Settings",
    description: "Customize Docker connections, themes, refresh intervals, and more.",
    color: "text-zinc-600",
    bgColor: "bg-zinc-500/10",
  },
];

async function checkDockerConnection() {
  isCheckingDocker = true;
  dockerConnected = null;
  try {
    dockerConnected = await testDockerConnection();
  } catch {
    dockerConnected = false;
  } finally {
    isCheckingDocker = false;
  }
}

function handleNext() {
  if (currentStep < TOTAL_STEPS - 1) {
    currentStep++;
    // kick off the docker check the first time we land on that step
    if (currentStep === 1 && dockerConnected === null) {
      checkDockerConnection();
    }
  }
}

function handleBack() {
  if (currentStep > 0) {
    currentStep--;
  }
}

function handleSkip() {
  onboardingStore.complete();
  currentStep = 0;
  onOpenChange(false);
}

function handleComplete() {
  onboardingStore.complete();
  currentStep = 0;
  onOpenChange(false);
}

function applyTheme(theme: "light" | "dark" | "system") {
  selectedTheme = theme;
  setMode(theme);
}

// start from the top each time it reopens
$effect(() => {
  if (open) {
    currentStep = 0;
    dockerConnected = null;
  }
});
</script>

<Dialog.Root bind:open onOpenChange={onOpenChange}>
  <Dialog.Content class="max-w-2xl max-h-[90vh] overflow-y-auto">
    <!-- Skip button -->
    <div class="absolute right-4 top-4 z-10">
      <Button variant="ghost" size="sm" onclick={handleSkip} class="text-muted-foreground text-xs">
        Skip
        <X class="ml-1 h-3 w-3" />
      </Button>
    </div>

    <!-- Step Content -->
    <div class="min-h-[400px] flex flex-col">
      <!-- Step 0: Welcome -->
      {#if currentStep === 0}
        <div class="flex-1 flex flex-col items-center justify-center text-center px-8 py-12">
          <div class="h-20 w-20 rounded-2xl bg-primary flex items-center justify-center mb-6">
            <ContainerIcon class="w-10 h-10 text-primary-foreground" />
          </div>
          <h2 class="text-3xl font-bold tracking-tight mb-3">Welcome to DocSee</h2>
          <p class="text-lg text-muted-foreground max-w-md">
            A modern, intuitive Docker management interface built for developers and DevOps engineers.
          </p>
          <p class="text-sm text-muted-foreground mt-4 max-w-sm">
            Let's get you set up in just a few quick steps.
          </p>
        </div>
      {/if}

      <!-- Step 1: Docker Check -->
      {#if currentStep === 1}
        <div class="flex-1 flex flex-col items-center justify-center text-center px-8 py-12">
          <h2 class="text-2xl font-bold tracking-tight mb-2">Docker Connection</h2>
          <p class="text-muted-foreground mb-8">
            Let's make sure Docker is running and accessible.
          </p>

          <div class="w-full max-w-sm space-y-6">
            {#if isCheckingDocker}
              <div class="flex flex-col items-center gap-4 py-8">
                <RefreshCw class="h-12 w-12 animate-spin text-muted-foreground" />
                <p class="text-sm text-muted-foreground">Checking Docker connection...</p>
              </div>
            {:else if dockerConnected === true}
              <div class="flex flex-col items-center gap-4 py-8">
                <div class="h-16 w-16 rounded-full bg-green-500/10 flex items-center justify-center">
                  <CheckCircle class="h-8 w-8 text-green-600" />
                </div>
                <div>
                  <p class="font-medium text-green-600">Docker is running and accessible!</p>
                  <p class="text-sm text-muted-foreground mt-1">You're ready to manage your containers.</p>
                </div>
              </div>
            {:else if dockerConnected === false}
              <div class="flex flex-col items-center gap-4 py-8">
                <div class="h-16 w-16 rounded-full bg-red-500/10 flex items-center justify-center">
                  <XCircle class="h-8 w-8 text-red-600" />
                </div>
                <div>
                  <p class="font-medium text-red-600">Could not connect to Docker.</p>
                  <div class="text-sm text-muted-foreground mt-2 space-y-1">
                    <p class="font-medium">Troubleshooting tips:</p>
                    <ul class="text-left list-disc list-inside space-y-1">
                      <li>Make sure Docker Desktop is running</li>
                      <li>Check that the Docker daemon is started</li>
                      <li>Verify Docker socket permissions</li>
                      <li>Try <code class="text-xs bg-muted px-1 py-0.5 rounded">docker info</code> in your terminal</li>
                    </ul>
                  </div>
                </div>
                <Button variant="outline" size="sm" onclick={checkDockerConnection}>
                  <RefreshCw class="mr-2 h-4 w-4" />
                  Retry
                </Button>
              </div>
            {:else}
              <div class="flex flex-col items-center gap-4 py-8">
                <Button onclick={checkDockerConnection}>
                  Check Docker Connection
                </Button>
              </div>
            {/if}
          </div>
        </div>
      {/if}

      <!-- Step 2: Feature Tour -->
      {#if currentStep === 2}
        <div class="flex-1 px-6 py-8">
          <div class="text-center mb-6">
            <h2 class="text-2xl font-bold tracking-tight mb-2">Key Features</h2>
            <p class="text-muted-foreground">Here's what you can do with DocSee.</p>
          </div>
          <div class="grid grid-cols-2 gap-3">
            {#each features as feature}
              <div class="rounded-lg border p-4 hover:border-muted-foreground/30 transition-colors">
                <div class="flex items-start gap-3">
                  <div class="rounded-lg {feature.bgColor} p-2 shrink-0">
                    <feature.icon class="h-5 w-5 {feature.color}" />
                  </div>
                  <div class="min-w-0">
                    <p class="font-medium text-sm">{feature.title}</p>
                    <p class="text-xs text-muted-foreground mt-0.5 leading-relaxed">{feature.description}</p>
                  </div>
                </div>
              </div>
            {/each}
          </div>
        </div>
      {/if}

      <!-- Step 3: Theme Select -->
      {#if currentStep === 3}
        <div class="flex-1 flex flex-col items-center justify-center px-8 py-12">
          <h2 class="text-2xl font-bold tracking-tight mb-2">Choose Your Theme</h2>
          <p class="text-muted-foreground mb-8">
            Pick a visual style that suits you. You can change this later in Settings.
          </p>

          <div class="grid grid-cols-3 gap-4 w-full max-w-md">
            <!-- Light -->
            <button
              type="button"
              onclick={() => applyTheme("light")}
              class="flex flex-col items-center gap-3 p-4 rounded-lg border-2 transition-all
                {selectedTheme === 'light' ? 'border-primary bg-primary/5' : 'border-border hover:border-muted-foreground/30'}"
            >
              <div class="h-12 w-12 rounded-full bg-white border-2 border-zinc-200 flex items-center justify-center">
                <Sun class="h-6 w-6 text-yellow-500" />
              </div>
              <span class="text-sm font-medium">Light</span>
              {#if selectedTheme === "light"}
                <Badge variant="default" class="text-xs">Active</Badge>
              {/if}
            </button>

            <!-- Dark -->
            <button
              type="button"
              onclick={() => applyTheme("dark")}
              class="flex flex-col items-center gap-3 p-4 rounded-lg border-2 transition-all
                {selectedTheme === 'dark' ? 'border-primary bg-primary/5' : 'border-border hover:border-muted-foreground/30'}"
            >
              <div class="h-12 w-12 rounded-full bg-zinc-900 border-2 border-zinc-700 flex items-center justify-center">
                <Moon class="h-6 w-6 text-blue-400" />
              </div>
              <span class="text-sm font-medium">Dark</span>
              {#if selectedTheme === "dark"}
                <Badge variant="default" class="text-xs">Active</Badge>
              {/if}
            </button>

            <!-- Auto -->
            <button
              type="button"
              onclick={() => applyTheme("system")}
              class="flex flex-col items-center gap-3 p-4 rounded-lg border-2 transition-all
                {selectedTheme === 'system' ? 'border-primary bg-primary/5' : 'border-border hover:border-muted-foreground/30'}"
            >
              <div class="h-12 w-12 rounded-full bg-gradient-to-br from-white to-zinc-900 border-2 border-zinc-400 flex items-center justify-center">
                <Monitor class="h-6 w-6 text-zinc-500" />
              </div>
              <span class="text-sm font-medium">Auto</span>
              {#if selectedTheme === "system"}
                <Badge variant="default" class="text-xs">Active</Badge>
              {/if}
            </button>
          </div>
        </div>
      {/if}

      <!-- Step 4: Done -->
      {#if currentStep === 4}
        <div class="flex-1 flex flex-col items-center justify-center text-center px-8 py-12">
          <div class="h-20 w-20 rounded-full bg-green-500/10 flex items-center justify-center mb-6">
            <Rocket class="w-10 h-10 text-green-600" />
          </div>
          <h2 class="text-3xl font-bold tracking-tight mb-3">You're All Set!</h2>
          <p class="text-lg text-muted-foreground max-w-md mb-2">
            Start managing your Docker environment with DocSee.
          </p>
          <p class="text-sm text-muted-foreground max-w-sm mb-8">
            Press <kbd class="px-1.5 py-0.5 bg-muted rounded text-xs font-mono">?</kbd> anytime to see keyboard shortcuts.
          </p>
          <Button size="lg" onclick={handleComplete} class="min-w-[200px]">
            <Rocket class="mr-2 h-5 w-5" />
            Get Started
          </Button>
        </div>
      {/if}
    </div>

    <!-- Footer: Navigation -->
    <div class="border-t pt-4 mt-4">
      <div class="flex items-center justify-between">
        <!-- Back button -->
        <div>
          {#if currentStep > 0 && currentStep < TOTAL_STEPS - 1}
            <Button variant="ghost" onclick={handleBack}>
              <ArrowLeft class="mr-2 h-4 w-4" />
              Back
            </Button>
          {:else}
            <div></div>
          {/if}
        </div>

        <!-- Step indicator dots -->
        <div class="flex items-center gap-2">
          {#each Array(TOTAL_STEPS) as _, i}
            <button
              type="button"
              onclick={() => {
                if (i <= currentStep) currentStep = i;
              }}
              class="h-2 rounded-full transition-all
                {i === currentStep ? 'w-6 bg-primary' : i < currentStep ? 'w-2 bg-primary/60' : 'w-2 bg-muted-foreground/30'}"
              aria-label="Step {i + 1}: {stepLabels[i]}"
            ></button>
          {/each}
        </div>

        <!-- Next button -->
        <div>
          {#if currentStep < TOTAL_STEPS - 1}
            <Button onclick={handleNext}>
              Next
              <ArrowRight class="ml-2 h-4 w-4" />
            </Button>
          {:else}
            <div></div>
          {/if}
        </div>
      </div>
    </div>
  </Dialog.Content>
</Dialog.Root>
