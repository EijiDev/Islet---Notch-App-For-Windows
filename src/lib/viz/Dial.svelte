<script lang="ts">
  import type { Snippet } from "svelte";

  // Segmented circular dial: `ticks` radial ticks, the first `fraction`
  // of them lit in the accent. Used for the focus timer, which depletes
  // tick by tick. Ticks are keyed, so each second at most one tick flips.
  let {
    fraction,
    ticks = 60,
    size = 132,
    children,
  }: {
    /** 0–1 lit portion (1 = full). */
    fraction: number;
    ticks?: number;
    size?: number;
    children?: Snippet;
  } = $props();

  let lit = $derived(Math.ceil(Math.max(0, Math.min(1, fraction)) * ticks));
  const c = $derived(size / 2);
  // Tick geometry scales with the dial so small dials stay delicate.
  let inset = $derived(size * 0.025);
  let minor = $derived(size * 0.05);
  let majorLen = $derived(size * 0.08);
  let sw = $derived(Math.max(1.2, size * 0.016));
</script>

<div class="dial" style:width={`${size}px`} style:height={`${size}px`}>
  <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} aria-hidden="true">
    {#each { length: ticks } as _, i (i)}
      {@const major = i % 5 === 0}
      <line
        x1={c}
        y1={inset}
        x2={c}
        y2={inset + (major ? majorLen : minor)}
        stroke-width={major ? sw * 1.3 : sw}
        transform={`rotate(${(i / ticks) * 360} ${c} ${c})`}
        class:on={i < lit}
        class:major
      />
    {/each}
  </svg>
  <div class="center">
    {@render children?.()}
  </div>
</div>

<style>
  .dial {
    position: relative;
    flex-shrink: 0;
  }

  line {
    stroke: var(--color-track);
    stroke-linecap: round;
  }

  line.on {
    stroke: var(--color-accent);
  }

  .center {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }
</style>
