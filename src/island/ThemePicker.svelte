<script lang="ts">
  // Theme cards with LIVE previews: each card renders the real island Panel
  // (header, Home view, dock: the actual components with live data),
  // scaled down and scoped to that theme by setting its tokens as CSS
  // custom properties on the card. Nothing here is a static image.
  // Used by the first-run onboarding and by Settings › Appearance.
  import Panel from "./Panel.svelte";
  import { THEMES, THEME_ORDER, themeVars, type ThemeId } from "../lib/tokens";

  let {
    selected,
    onselect,
    scale = 0.3,
    columns = 3,
  }: { selected: ThemeId; onselect: (id: ThemeId) => void; scale?: number; columns?: number } = $props();

  const PANEL_W = 760;
  const PANEL_H = 360;
  const noop = () => {};

  function styleFor(id: ThemeId): string {
    return Object.entries(themeVars(THEMES[id]))
      .map(([k, v]) => `${k}: ${v}`)
      .join("; ");
  }
</script>

<div class="grid" style:--cols={columns} role="radiogroup" aria-label="Theme">
  {#each THEME_ORDER as id (id)}
    {@const t = THEMES[id]}
    <button
      class="card-btn"
      class:on={selected === id}
      role="radio"
      aria-checked={selected === id}
      aria-label={`${t.name}: ${t.description}`}
      onclick={() => onselect(id)}
      style={styleFor(id)}
    >
      <span
        class="preview"
        style:width={`${PANEL_W * scale}px`}
        style:height={`${PANEL_H * scale}px`}
      >
        <span class="scaled" style:transform={`scale(${scale})`} inert aria-hidden="true">
          <Panel onToggleTheme={noop} onOpenSettings={noop} onClose={noop} />
        </span>
      </span>
      <span class="meta">
        <span class="swatch"></span>
        <span class="name">{t.name}</span>
        <span class="desc">{t.description}</span>
      </span>
    </button>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(var(--cols), max-content);
    gap: 14px;
    justify-content: center;
  }

  .card-btn {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px;
    border: none;
    border-radius: 18px;
    /* Each card wears its own theme (vars set inline). */
    background: var(--color-card);
    color: var(--color-text);
    font: inherit;
    text-align: left;
    cursor: pointer;
    box-shadow: inset 0 0 0 1px transparent;
    transition:
      box-shadow 160ms ease,
      transform var(--press-ms) ease-out;
  }

  .card-btn:hover {
    background: var(--color-hover);
  }

  .card-btn.on {
    box-shadow: inset 0 0 0 2px var(--color-accent);
  }

  .preview {
    position: relative;
    display: block;
    overflow: hidden;
    border-radius: 12px;
    background: var(--color-bg);
  }

  .scaled {
    position: absolute;
    top: 0;
    left: 0;
    width: 760px;
    height: 360px;
    transform-origin: top left;
    background: var(--color-bg);
    pointer-events: none;
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0 4px 2px;
    min-width: 0;
  }

  .swatch {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
    background: var(--color-accent);
  }

  .name {
    font-size: var(--font-size-sm);
    font-weight: 600;
  }

  .desc {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
