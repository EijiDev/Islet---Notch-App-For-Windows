<script lang="ts">
  import { onMount } from "svelte";
  import { applyTokens, mergeSettings } from "../lib/theme";
  import { baseTokens } from "../lib/tokens";
  import { closeRuler, getSettings } from "../lib/ipc";

  // Everything is measured in CSS px and reported in *physical* px
  // (× devicePixelRatio), since that's what designers compare against
  // screenshots and what the overlay window spans exactly.
  const dpr = window.devicePixelRatio || 1;

  let cursor = $state({ x: -100, y: -100 });
  let start = $state<{ x: number; y: number } | null>(null);
  let end = $state<{ x: number; y: number } | null>(null);
  let dragging = $state(false);

  onMount(async () => {
    applyTokens(baseTokens);
    const s = await getSettings().catch(() => null);
    if (s) applyTokens(mergeSettings(s));
  });

  function constrain(p: { x: number; y: number }, shift: boolean) {
    if (!shift || !start) return p;
    return Math.abs(p.x - start.x) > Math.abs(p.y - start.y) ? { x: p.x, y: start.y } : { x: start.x, y: p.y };
  }

  function down(e: PointerEvent) {
    if (e.button === 2) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    start = { x: e.clientX, y: e.clientY };
    end = start;
    dragging = true;
  }

  function move(e: PointerEvent) {
    cursor = { x: e.clientX, y: e.clientY };
    if (dragging) end = constrain(cursor, e.shiftKey);
  }

  function up() {
    dragging = false;
  }

  function key(e: KeyboardEvent) {
    if (e.key === "Escape") void closeRuler();
  }

  let rect = $derived(
    start && end
      ? {
          x: Math.min(start.x, end.x),
          y: Math.min(start.y, end.y),
          w: Math.abs(end.x - start.x),
          h: Math.abs(end.y - start.y),
        }
      : null
  );
  const px = (v: number) => Math.round(v * dpr);
</script>

<svelte:window onkeydown={key} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="overlay"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  oncontextmenu={(e) => {
    e.preventDefault();
    void closeRuler();
  }}
>
  <!-- Crosshair: two 1px lines moved with transform only. -->
  <div class="hline" style:transform={`translateY(${cursor.y}px)`}></div>
  <div class="vline" style:transform={`translateX(${cursor.x}px)`}></div>

  {#if rect && (rect.w > 0 || rect.h > 0)}
    <div
      class="rect"
      style:transform={`translate(${rect.x}px, ${rect.y}px)`}
      style:width={`${Math.max(1, rect.w)}px`}
      style:height={`${Math.max(1, rect.h)}px`}
    ></div>
    <div class="badge" style:transform={`translate(${rect.x + rect.w + 10}px, ${rect.y + rect.h + 10}px)`}>
      {#if rect.h === 0}
        {px(rect.w)} px
      {:else if rect.w === 0}
        {px(rect.h)} px
      {:else}
        {px(rect.w)} × {px(rect.h)} px
        <span class="muted">· diag {px(Math.hypot(rect.w, rect.h))}</span>
      {/if}
    </div>
  {/if}

  <div class="coords" style:transform={`translate(${cursor.x + 14}px, ${cursor.y - 28}px)`}>
    {px(cursor.x)}, {px(cursor.y)}
  </div>

  <div class="help surface">
    Drag to measure · Shift locks to a line · Esc or right-click to close
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    cursor: crosshair;
    background: var(--color-scrim);
    user-select: none;
    overflow: hidden;
  }

  .hline,
  .vline,
  .rect,
  .badge,
  .coords {
    position: absolute;
    left: 0;
    top: 0;
    pointer-events: none;
    will-change: transform;
  }

  .hline {
    width: 100%;
    height: 1px;
    background: color-mix(in srgb, var(--color-accent) 70%, transparent);
  }

  .vline {
    width: 1px;
    height: 100%;
    background: color-mix(in srgb, var(--color-accent) 70%, transparent);
  }

  .rect {
    border: 1px solid var(--color-accent);
    background: color-mix(in srgb, var(--color-accent) 14%, transparent);
  }

  .badge,
  .coords {
    padding: 4px 10px;
    border-radius: var(--radius-pill);
    background: var(--color-bg);
    border: 1px solid var(--color-border);
    color: var(--color-text);
    font-size: var(--font-size-sm);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .coords {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .help {
    position: absolute;
    left: 50%;
    bottom: 40px;
    transform: translateX(-50%);
    padding: 8px 16px;
    border-radius: var(--radius-pill);
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
    pointer-events: none;
  }
</style>
