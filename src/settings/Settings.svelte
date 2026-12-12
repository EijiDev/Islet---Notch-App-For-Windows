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
</script>

<main class="panel surface">
  <h1>Settings</h1>

  <h2>Appearance</h2>
  <ThemePicker
    selected={settings.theme}
    onselect={(id: ThemeId) => update({ theme: id, accent: THEMES[id].accent })}
    scale={0.2}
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

  <label class="toggle">
    <input
      type="checkbox"
      checked={settings.syncTaskbar}
      onchange={(e) => update({ syncTaskbar: (e.currentTarget as HTMLInputElement).checked })}
    />
    <span class="text">
      <span class="t">Sync taskbar with theme</span>
      <span class="hint">The custom taskbar (Phase 4) uses the same theme tokens</span>
    </span>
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
</main>

<style>
  .panel {
    /* The window is 900 px wide; a single settings column stretched that
       far makes every select and slider awkwardly long, so cap and centre. */
    max-width: 640px;
    margin: var(--space-lg) auto;
    padding: var(--space-lg);
    border-radius: var(--radius-card);
    display: flex;
    flex-direction: column;
    gap: var(--space-md);
    /* theme.css hides body overflow (right for the island); the settings
       list can be taller than the window, so scroll inside the panel. */
    max-height: calc(100vh - 2 * var(--space-lg));
    overflow-y: auto;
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
</style>
