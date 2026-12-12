<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import Icon, { type IconName } from "../lib/Icon.svelte";
  import BatteryGlyph from "../lib/viz/BatteryGlyph.svelte";
  import { nav } from "./nav.svelte";
  import { battery } from "./data/battery.svelte";
  import { ticker } from "./data/focus.svelte";
  import { tickerItems } from "./data/ticker.svelte";
  import { weather, weatherUnit, weatherPlace, weatherUi } from "./data/weather.svelte";

  let {
    icon,
    title,
    subtitle,
    onToggleTheme,
    onOpenSettings,
    onClose,
  }: {
    icon: IconName;
    title: string;
    subtitle: string;
    onToggleTheme: () => void;
    onOpenSettings: () => void;
    onClose: () => void;
  } = $props();

  // Status rail: rotates every 4 s, but only when there's more than one
  // relevant thing to say.
  let index = $state(0);
  onMount(() => {
    const unsub = ticker.subscribe();
    const t = setInterval(() => index++, 4000);
    return () => {
      unsub();
      clearInterval(t);
    };
  });

  let items = $derived(tickerItems(ticker.now));
  let item = $derived(items.length ? items[index % items.length] : null);

  function toggleUnit() {
    weatherUnit.value = weatherUnit.value === "celsius" ? "fahrenheit" : "celsius";
    void weather.refresh(true);
  }
</script>

<header class="header">
  <div class="identity">
    <span class="section-icon"><Icon name={icon} size={14} stroke={2} /></span>
    <div class="titles">
      <span class="title">{title}</span>
      <span class="subtitle">{subtitle}</span>
    </div>
  </div>

  <div class="rail" aria-live="polite">
    {#if item}
      {#key item.id}
        <span
          class="tick"
          class:urgent={item.urgent}
          in:fly={{ y: 8, duration: 260, opacity: 0 }}
          out:fly={{ y: -8, duration: 200, opacity: 0 }}
        >
          <Icon name={item.icon} size={12} />
          <span class="tick-text">{item.text}</span>
        </span>
      {/key}
    {/if}
  </div>

  <div class="actions">
    {#if nav.active === "weather" && !nav.editingDock && weatherPlace.value}
      <button class="chip" onclick={toggleUnit} aria-label="Switch units">
        {weatherUnit.value === "celsius" ? "°C" : "°F"}
      </button>
      <button class="chip" onclick={() => (weatherUi.picking = true)}>
        <Icon name="globe" size={11} /> Change city
      </button>
    {/if}
    {#if battery.present}
      <button class="glyph-btn" onclick={() => nav.go("battery")} aria-label="Battery details">
        <BatteryGlyph percent={battery.percent} charging={battery.charging} low={battery.low} />
      </button>
    {/if}
    <button class="icon-btn" onclick={onToggleTheme} aria-label="Toggle theme"><Icon name="contrast" size={14} /></button>
    <button class="icon-btn" onclick={onOpenSettings} aria-label="Settings"><Icon name="settings" size={14} /></button>
    <button class="icon-btn" onclick={onClose} aria-label="Close"><Icon name="x" size={14} /></button>
  </div>
</header>

<style>
  .header {
    display: grid;
    /* The rail shrinks first when the right side grows (Weather pills). */
    grid-template-columns: minmax(150px, 1fr) minmax(0, 260px) minmax(max-content, 1fr);
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-md) var(--space-lg);
  }

  .identity {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    min-width: 0;
  }

  .section-icon {
    width: 28px;
    height: 28px;
    border-radius: 10px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--color-text);
    background: var(--color-icon-tile);
  }

  .titles {
    display: flex;
    flex-direction: column;
    line-height: 1.25;
    min-width: 0;
  }

  .title {
    font-size: var(--font-size-md);
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .subtitle {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Status rail: one line, crossfading/sliding between items. */
  .rail {
    position: relative;
    width: 100%;
    min-width: 0;
    height: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .tick {
    position: absolute;
    max-width: 100%;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 10px;
    border-radius: var(--radius-pill);
    background: var(--color-card);
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .tick :global(svg) {
    color: var(--color-text-muted);
    flex-shrink: 0;
  }

  .tick.urgent {
    color: var(--color-text);
  }

  .tick-text {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-variant-numeric: tabular-nums;
  }

  .actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 6px;
  }

  .glyph-btn {
    border: none;
    background: none;
    padding: 0 4px;
    color: inherit;
    cursor: pointer;
    display: flex;
  }

  .icon-btn {
    width: 28px;
    height: 28px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: none;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  .icon-btn:hover {
    background: var(--color-card);
    color: var(--color-text);
  }
</style>
