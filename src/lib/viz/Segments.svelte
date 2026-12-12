<script lang="ts">
  // Segmented capsule bar: the product's one gauge shape (CPU, RAM, disk,
  // battery, volume, weather ranges, humidity…). Cells are keyed by index
  // so a value change only toggles the cells that actually flipped.
  let {
    value = 0,
    from = 0,
    count = 20,
    height = 8,
    color = "var(--color-accent)",
    label,
  }: {
    /** End of the filled span, 0–100. */
    value?: number;
    /** Start of the filled span, 0–100 (ranges, e.g. a day's low→high). */
    from?: number;
    count?: number;
    height?: number;
    color?: string;
    label?: string;
  } = $props();

  let lo = $derived(Math.max(0, Math.min(100, Math.min(from, value))));
  let hi = $derived(Math.max(0, Math.min(100, Math.max(from, value))));

  // A cell is lit when its center lies inside [lo, hi]. A non-empty span
  // too narrow to cover any center still lights the one cell it's in, so
  // "3%" never renders as an empty bar.
  let cells = $derived.by(() => {
    const lit = Array.from({ length: count }, (_, i) => {
      const center = ((i + 0.5) / count) * 100;
      return hi > lo && center >= lo && center <= hi;
    });
    if (hi > lo && !lit.includes(true)) {
      lit[Math.min(count - 1, Math.floor((((lo + hi) / 2) / 100) * count))] = true;
    }
    return lit;
  });
</script>

<div
  class="seg"
  style:height={`${height}px`}
  style:--seg-color={color}
  role={label ? "meter" : undefined}
  aria-label={label}
  aria-valuenow={label ? Math.round(value) : undefined}
  aria-valuemin={label ? 0 : undefined}
  aria-valuemax={label ? 100 : undefined}
>
  {#each cells as on, i (i)}
    <span class:on></span>
  {/each}
</div>

<style>
  .seg {
    display: flex;
    gap: var(--segment-gap);
    width: 100%;
  }

  span {
    flex: 1;
    border-radius: 2px;
    background: var(--color-track);
  }

  span:first-child {
    border-top-left-radius: 999px;
    border-bottom-left-radius: 999px;
  }

  span:last-child {
    border-top-right-radius: 999px;
    border-bottom-right-radius: 999px;
  }

  span.on {
    background: var(--seg-color);
  }
</style>
