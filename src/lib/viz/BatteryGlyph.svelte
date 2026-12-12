<script lang="ts">
  // Tiny 5-cell battery glyph. The percentage appears on hover/focus
  // instead of always taking header space.
  let {
    percent,
    charging = false,
    low = false,
  }: { percent: number; charging?: boolean; low?: boolean } = $props();

  let cells = $derived(Math.max(percent > 0 ? 1 : 0, Math.ceil(percent / 20)));
</script>

<span class="glyph" class:charging class:low role="img" aria-label={`Battery ${percent}%${charging ? ", charging" : ""}`}>
  <span class="pct num" aria-hidden="true">{percent}%</span>
  <span class="body" aria-hidden="true">
    {#each { length: 5 } as _, i (i)}
      <i class:on={i < cells}></i>
    {/each}
  </span>
  <span class="tip" aria-hidden="true"></span>
</span>

<style>
  .glyph {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 1px;
    height: 20px;
    padding: 0 2px;
    outline: none;
  }

  .body {
    display: flex;
    gap: 1.5px;
    padding: 2px;
    border-radius: 4px;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--color-text) 28%, transparent);
  }

  i {
    width: 3px;
    height: 8px;
    border-radius: 1px;
    background: var(--color-track);
  }

  i.on {
    background: var(--color-text);
  }

  .charging i.on {
    background: var(--accent-charging);
  }

  .low i.on {
    background: var(--accent-low);
  }

  .tip {
    width: 2px;
    height: 5px;
    border-radius: 0 1px 1px 0;
    background: color-mix(in srgb, var(--color-text) 28%, transparent);
  }

  .pct {
    position: absolute;
    right: calc(100% + 6px);
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    opacity: 0;
    transform: translateX(4px);
    transition:
      opacity 140ms,
      transform 140ms;
    pointer-events: none;
  }

  .glyph:hover .pct,
  :global(:focus-visible) > .glyph .pct {
    opacity: 1;
    transform: none;
  }
</style>
