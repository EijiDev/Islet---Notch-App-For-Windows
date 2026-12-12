<script lang="ts">
  import { onMount } from "svelte";
  import { applySettings, type Settings } from "../lib/theme";
  import ThemePicker from "../island/ThemePicker.svelte";
  import {
    getSettings,
    setSettings,
    onSettingsChanged,
    notificationsStatus,
    notificationsRequest,
    openOnboarding,
    type NotificationAccess,
  } from "../lib/ipc";
  import { activityConfig, type ActivityConfig } from "../lib/activityConfig.svelte";
  import { baseTokens, THEMES, type Finish, type ThemeId } from "../lib/tokens";
  import { getVersion } from "@tauri-apps/api/app";
  import type { Update } from "@tauri-apps/plugin-updater";
  import { findUpdate, installUpdate } from "../lib/updater";

  let settings = $state<Settings>({
    accent: baseTokens.color.accent,
    finish: baseTokens.finish,
    radiusIsland: baseTokens.radius.island,
    radiusCard: baseTokens.radius.card,
    theme: "graphite",
    notchOpacity: 0.85,
    syncTaskbar: true,
    onboardingDone: true,
  });

  const finishes: Finish[] = ["solid", "metal", "glass", "gradient"];

  onMount(async () => {
    settings = await getSettings();
    applySettings(settings);
    await onSettingsChanged((s) => {
      settings = s;
      applySettings(s);
    });
  });

  async function update(patch: Partial<Settings>) {
    settings = { ...settings, ...patch };
    await setSettings(settings);
  }

  // --- Live activities (Phase 3) ---------------------------------------------
  const toggles: [keyof ActivityConfig, string, string][] = [
    ["media", "Now playing", "Track changes, album art and controls"],
    ["charging", "Charging", "Charger plugged in / unplugged"],
    ["volumeOsd", "Volume OSD", "Replaces the Windows volume flyout (intercepts only the volume keys)"],
    ["brightnessOsd", "Brightness OSD", "Laptop panel only; Windows' own flyout still appears"],
    ["timer", "Timer done", "Pomodoro and custom timers"],
    ["notifications", "Notifications", "Shows other apps' notifications in the notch"],
  ];

  let notifAccess = $state<NotificationAccess | "checking">("checking");

  onMount(async () => {
    notifAccess = await notificationsStatus().catch(() => "unavailable" as const);
  });

  async function toggle(key: keyof ActivityConfig, on: boolean) {
    if (key === "notifications" && on && notifAccess !== "allowed") {
      // Shows Windows' consent prompt the first time.
      notifAccess = await notificationsRequest().catch(() => "unavailable" as const);
      if (notifAccess !== "allowed") return;
    }
    activityConfig.value[key] = on;
  }

  // --- Updates ---------------------------------------------------------------
  let version = $state("");
  let upd = $state<Update | null>(null);
  let updState = $state<"idle" | "checking" | "latest" | "available" | "installing" | "error">("idle");
  let updProgress = $state<number | null>(null);
  let updError = $state("");

  async function checkUpdates() {
    updState = "checking";
    updError = "";
    try {
      upd = await findUpdate();
      updState = upd ? "available" : "latest";
    } catch (e) {
      updState = "error";
      updError = String(e);
    }
  }

  async function runUpdate() {
    if (!upd) return;
    updState = "installing";
    updProgress = null;
    try {
      await installUpdate(upd, (f) => (updProgress = f));
    } catch (e) {
      updState = "error";
      updError = String(e);
    }
  }

  onMount(async () => {
    version = await getVersion();
    void checkUpdates();
  });
</script>

<main class="page surface">
  <div class="panel">
  <h1>Settings</h1>

  <h2>Updates</h2>
  <div class="upd">
    <div class="text">
      {#if updState === "available" && upd}
        <span class="t">Version {upd.version} is available</span>
        <span class="hint">You have {version}. Islet restarts after updating.</span>
      {:else if updState === "installing"}
        <span class="t">Updating…</span>
        <span class="hint">
          {updProgress === null ? "Downloading" : `Downloading ${Math.round(updProgress * 100)}%`}
        </span>
      {:else if updState === "checking"}
        <span class="t">Islet {version}</span>
        <span class="hint">Checking for updates…</span>
      {:else if updState === "latest"}
        <span class="t">Islet {version}</span>
        <span class="hint">You're on the latest version.</span>
      {:else if updState === "error"}
        <span class="t">Islet {version}</span>
        <span class="hint" title={updError}>Couldn't check for updates. Check your connection.</span>
      {:else}
        <span class="t">Islet {version}</span>
      {/if}
    </div>
    {#if updState === "available"}
      <button class="btn small primary" onclick={runUpdate}>Update now</button>
    {:else}
      <button class="btn small" onclick={checkUpdates} disabled={updState === "checking" || updState === "installing"}>
        Check again
      </button>
    {/if}
  </div>

  <h2>Appearance</h2>
  <ThemePicker
    selected={settings.theme}
    onselect={(id: ThemeId) => update({ theme: id, accent: THEMES[id].accent })}
    scale={0.38}
    columns={2}
  />

  <label>
    Closed notch opacity: <span class="num">{Math.round(settings.notchOpacity * 100)}%</span>
    <input
      type="range"
      min="30"
      max="100"
      step="5"
      value={Math.round(settings.notchOpacity * 100)}
      oninput={(e) => update({ notchOpacity: Number((e.currentTarget as HTMLInputElement).value) / 100 })}
    />
  </label>

  <button class="btn small rerun" onclick={() => void openOnboarding()}>Re-run setup</button>

  <label>
    Accent override
    <input
      type="color"
      value={settings.accent}
      oninput={(e) => update({ accent: (e.currentTarget as HTMLInputElement).value })}
    />
  </label>

  <label>
    Finish
    <select
      value={settings.finish}
      onchange={(e) => update({ finish: (e.currentTarget as HTMLSelectElement).value as Finish })}
    >
      {#each finishes as f (f)}
        <option value={f}>{f}</option>
      {/each}
    </select>
  </label>

  <label>
    Island radius: {settings.radiusIsland}px
    <input
      type="range"
      min="8"
      max="40"
      value={settings.radiusIsland}
      oninput={(e) => update({ radiusIsland: Number((e.currentTarget as HTMLInputElement).value) })}
    />
  </label>

  <label>
    Card radius: {settings.radiusCard}px
    <input
      type="range"
      min="4"
      max="28"
      value={settings.radiusCard}
      oninput={(e) => update({ radiusCard: Number((e.currentTarget as HTMLInputElement).value) })}
    />
  </label>

  <h2>Live activities</h2>
  {#each toggles as [key, title, hint] (key)}
    <label class="toggle">
      <input
        type="checkbox"
        checked={activityConfig.value[key]}
        onchange={(e) => toggle(key, (e.currentTarget as HTMLInputElement).checked)}
      />
      <span class="text">
        <span class="t">{title}</span>
        <span class="hint">
          {hint}
          {#if key === "notifications" && notifAccess === "denied"}
            — access is off. Turn on Settings › Privacy &amp; security › Notifications, then try again.
          {:else if key === "notifications" && notifAccess === "unavailable"}
            — not available on this Windows build.
          {/if}
        </span>
      </span>
    </label>
  {/each}
  </div>
</main>

<style>
  /* The whole window is one plain page that scrolls, so the scrollbar
     runs the full height of the window edge instead of a boxed panel. */
  .page {
    position: fixed;
    inset: 0;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--color-track) transparent;
  }

  .panel {
    /* The window is 900 px wide; a single settings column stretched that
       far makes every select and slider awkwardly long, so cap and centre. */
    max-width: 700px;
    margin: 0 auto;
    padding: var(--space-lg) var(--space-lg) calc(var(--space-lg) * 2);
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
  }

  h1 {
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
    margin: 0;
  }

  .rerun {
    align-self: flex-start;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }

  h2 {
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-medium);
    margin: var(--space-sm) 0 0;
    color: var(--color-text);
  }

  .toggle {
    flex-direction: row;
    align-items: flex-start;
    gap: var(--space-sm);
    cursor: pointer;
  }

  .toggle input {
    margin-top: 3px;
    accent-color: var(--color-accent);
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .t {
    color: var(--color-text);
  }

  .hint {
    font-size: var(--font-size-xs);
  }

  .upd {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-md);
    padding: var(--space-sm) var(--space-md);
    border-radius: var(--radius-card);
    background: var(--color-card);
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }
</style>
