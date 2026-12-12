<script lang="ts">
  // Dot plot on a faint dot grid: the history-chart half of the motif.
  // Each column is one sample; rows are quantized levels.
  //   mode "stack": the column lights up to its level (dim), with the top
  //                 dot at full accent: reads like a dot-matrix bar chart.
  //   mode "point": only the level dot is lit: reads like a line.
  // SVG with keyed circles, so a new sample only rewrites the classes of
  // dots whose state changed.
  let {
    values,
    capacity = values.length,
    max,
    min = 0,
    rows = 7,
    height = 48,
    mode = "stack",
    highlight,
    color = "var(--color-accent)",
  }: {
    values: number[];
    capacity?: number;
    max?: number;
    min?: number;
    rows?: number;
    height?: number;
    mode?: "stack" | "point";
    /** Column index to mark (e.g. "now"). */
    highlight?: number;
    color?: string;
  } = $props();

  let width = $state(0);

  let peak = $derived(max ?? Math.max(min + 1, ...values));
  let offset = $derived(capacity - values.length);
  let colW = $derived(width / Math.max(1, capacity));
  let rowH = $derived(height / rows);
  let r = $derived(Math.max(1.1, Math.min(colW, rowH) * 0.26));

  function level(v: number): number {
    const t = (Math.min(Math.max(v, min), peak) - min) / Math.max(1e-9, peak - min);
    // Any non-zero value shows at least one dot.
    return v > min ? Math.max(1, Math.round(t * rows)) : 0;
  }

  // State per dot: 0 off, 1 dim (stack body), 2 lit (level dot).
  function dotState(col: number, row: number): number {
    const i = col - offset;
    if (i < 0 || i >= values.length) return 0;
    const lv = level(values[i]);
    const fromBottom = rows - row; // 1..rows
    if (fromBottom === lv) return 2;
    if (mode === "stack" && fromBottom < lv) return 1;
    return 0;
  }
</script>

<div class="plot" bind:clientWidth={width} style:height={`${height}px`} style:--dot-color={color}>
  {#if width > 0}
    <svg {width} {height} aria-hidden="true">
      {#each { length: capacity } as _, col (col)}
        {@const cx = colW * col + colW / 2}
        {#each { length: rows } as _, row (row)}
          {@const s = dotState(col, row)}
          <circle {cx} cy={rowH * row + rowH / 2} {r} class:dim={s === 1} class:lit={s === 2} />
        {/each}
        {#if highlight === col}
          <circle {cx} cy={height - 1} r={1.6} class="now" />
        {/if}
      {/each}
    </svg>
  {/if}
</div>

<style>
  .plot {
    width: 100%;
  }

  svg {
    display: block;
    overflow: visible;
  }

  circle {
    fill: var(--color-track);
  }

  circle.dim {
    fill: color-mix(in srgb, var(--dot-color) 38%, transparent);
  }

  circle.lit {
    fill: var(--dot-color);
  }

  circle.now {
    fill: var(--color-accent);
  }
</style>
