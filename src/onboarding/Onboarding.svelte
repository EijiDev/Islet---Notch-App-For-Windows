<script lang="ts">
  // First-run setup: Welcome → Choose your look → You're set.
  // Shown before the island exists on screen; finishing saves the choice
  // (+ onboardingDone) and the island drops in from the top edge.
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Icon from "../lib/Icon.svelte";
  import ThemePicker from "../island/ThemePicker.svelte";
  import { applySettings, applyTokens, mergeSettings, type Settings } from "../lib/theme";
  import { baseTokens, THEMES, type ThemeId } from "../lib/tokens";
  import { getSettings, setSettings, finishOnboarding, MAIN_SHORTCUT } from "../lib/ipc";

  let step = $state(1);
  let dir = $state(1);
  let settings = $state<Settings | null>(null);
  let theme = $state<ThemeId>("graphite");
  let opacity = $state(85);
  let syncTaskbar = $state(true);
  let busy = $state(false);

  onMount(async () => {
    applyTokens(baseTokens);
    const s = await getSettings();
    settings = s;
    applySettings(s);
    theme = THEMES[s.theme] ? s.theme : "graphite";
    opacity = Math.round((s.notchOpacity ?? 0.85) * 100);
    syncTaskbar = s.syncTaskbar ?? true;
  });


  function go(n: number) {
    dir = n > step ? 1 : -1;
    step = n;
  }

  async function start() {
    if (!settings || busy) return;
    busy = true;
    await setSettings({
      ...settings,
      theme,
      accent: THEMES[theme].accent,
      notchOpacity: opacity / 100,
      syncTaskbar,
      onboardingDone: true,
    });
    await finishOnboarding();
  }

  const keys = MAIN_SHORTCUT.split("+");
  // The window itself wears the selected theme (radius/finish still from
  // settings). Colors crossfade: the accent through its registered
  // @property, surfaces via background-color transitions.
  $effect(() => {
    if (settings) applyTokens(mergeSettings({ ...settings, theme, accent: THEMES[theme].accent }));
  });
</script>

<main class="shell">
  <header class="bar" data-tauri-drag-region>
    <span class="brand" data-tauri-drag-region><span class="dot"></span> Island</span>
    <span class="steps" aria-label={`Step ${step} of 3`}>
      {#each [1, 2, 3] as s (s)}<i class:on={s <= step}></i>{/each}
    </span>
    <button class="close" aria-label="Close" onclick={() => void getCurrentWindow().close()}>
      <Icon name="x" size={14} />
    </button>
  </header>

  <div class="stage">
    {#key step}
      <section class="step" in:fly={{ x: 24 * dir, duration: 320, opacity: 0 }} out:fly={{ x: -24 * dir, duration: 200, opacity: 0 }}>
        {#if step === 1}
          <div class="center">
            <div class="hero-notch" aria-hidden="true"><span class="hd"></span><span class="ht num">9:41</span></div>
            <h1>Welcome</h1>
            <p class="lead">A notch for Windows that keeps timers, music, battery and weather in view, and opens into your widgets when you need them.</p>
            <button class="btn primary big-btn" onclick={() => go(2)}>Continue <Icon name="next" size={14} /></button>
          </div>
        {:else if step === 2}
          <div class="pick">
            <div class="titles">
              <h2>Choose your look</h2>
              <p class="muted">Every theme is live: these are the real widgets, just smaller.</p>
            </div>
            <ThemePicker selected={theme} onselect={(id) => (theme = id)} scale={0.33} columns={3} />
            <div class="controls">
              <label class="ctl">
                <span class="ctl-label">Closed notch opacity</span>
                <input type="range" min="30" max="100" step="5" bind:value={opacity} />
                <span class="num val">{opacity}%</span>
              </label>
              <label class="ctl toggle">
                <input type="checkbox" bind:checked={syncTaskbar} />
                <span class="switch" aria-hidden="true"></span>
                <span class="ctl-label">Sync taskbar with theme</span>
              </label>
            </div>
            <div class="nav">
              <button class="btn ghost" onclick={() => go(1)}>Back</button>
              <button class="btn primary" onclick={() => go(3)}>Continue <Icon name="next" size={14} /></button>
            </div>
          </div>
        {:else}
          <div class="center">
            <h1>You're set</h1>
            <p class="lead">Hover the notch to peek, click to open. Or use the shortcut from anywhere:</p>
            <div class="keys">
              {#each keys as k, i (k)}
                {#if i > 0}<span class="plus">+</span>{/if}
                <span class="kbd big-kbd">{k}</span>
              {/each}
            </div>
            <p class="muted small">Scroll on the notch for volume · middle-click to play/pause · right-click for more</p>
            <div class="nav center-nav">
              <button class="btn ghost" onclick={() => go(2)}>Back</button>
              <button class="btn primary big-btn" onclick={start} disabled={busy}>Start</button>
            </div>
          </div>
        {/if}
      </section>
    {/key}
  </div>
</main>

<style>
  :global(html),
  :global(body) {
    background: transparent;
  }

  .shell {
    position: relative;
    height: 100%;
    display: flex;
    flex-direction: column;
    border-radius: 24px;
    overflow: hidden;
    background: var(--color-bg);
    color: var(--color-text);
    transition:
      background-color 400ms ease,
      color 400ms ease;
  }

  .bar {
    height: 52px;
    flex-shrink: 0;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    padding: 0 16px 0 22px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--font-size-sm);
    font-weight: 600;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--color-accent);
  }

  .steps {
    display: flex;
    gap: 6px;
  }

  .steps i {
    width: 22px;
    height: 4px;
    border-radius: 2px;
    background: var(--color-track);
    transition: background-color 300ms;
  }

  .steps i.on {
    background: var(--color-accent);
  }

  .close {
    justify-self: end;
    width: 30px;
    height: 30px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--color-text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }

  .close:hover {
    background: var(--color-well);
    color: var(--color-text);
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .step {
    position: absolute;
    inset: 0;
    padding: 4px 32px 24px;
  }

  .center {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 14px;
  }

  h1 {
    margin: 0;
    font-size: 34px;
    font-weight: 700;
    letter-spacing: -0.03em;
  }

  h2 {
    margin: 0;
    font-size: 22px;
    font-weight: 650;
    letter-spacing: -0.02em;
  }

  .lead {
    margin: 0;
    max-width: 460px;
    color: var(--color-text-muted);
    font-size: var(--font-size-md);
    line-height: 1.5;
  }

  .small {
    font-size: var(--font-size-xs);
    margin: 0;
  }

  .hero-notch {
    width: 150px;
    height: 34px;
    margin-bottom: 10px;
    border-radius: 0 0 16px 16px;
    background: var(--color-card);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 30px;

  }

  .hd {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--color-accent);
  }

  .ht {
    font-size: 12px;
  }

  .big-btn {
    height: 40px;
    padding: 0 22px;
    font-size: var(--font-size-md);
  }

  .pick {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .titles {
    display: flex;
    align-items: baseline;
    gap: 14px;
  }

  .titles p {
    margin: 0;
    font-size: var(--font-size-sm);
  }

  .controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
    padding: 12px 16px;
    border-radius: 16px;
    background: var(--color-card);
    transition: background-color 400ms ease;
  }

  .ctl {
    display: flex;
    align-items: center;
    gap: 12px;
    cursor: pointer;
  }

  .ctl-label {
    font-size: var(--font-size-sm);
  }

  .ctl input[type="range"] {
    width: 200px;
    accent-color: var(--color-accent);
  }

  .val {
    width: 40px;
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }

  .toggle input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .switch {
    position: relative;
    width: 36px;
    height: 20px;
    border-radius: 10px;
    background: var(--color-track);
    transition: background-color 200ms;
  }

  .switch::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--color-text);
    transition: transform 200ms cubic-bezier(0.3, 1.4, 0.5, 1);
  }

  .toggle input:checked + .switch {
    background: var(--color-accent);
  }

  .toggle input:checked + .switch::after {
    transform: translateX(16px);
    background: var(--color-on-accent);
  }

  .toggle input:focus-visible + .switch {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .nav {
    margin-top: auto;
    display: flex;
    justify-content: space-between;
  }

  .center-nav {
    margin-top: 18px;
    gap: 12px;
  }

  .keys {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .big-kbd {
    height: 34px;
    padding: 0 14px;
    font-size: 15px;
    color: var(--color-text);
    border-radius: 9px;
  }

  .plus {
    color: var(--color-text-muted);
  }
</style>
