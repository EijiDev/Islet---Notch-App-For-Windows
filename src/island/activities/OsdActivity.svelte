<script lang="ts">
  import Icon from "../../lib/Icon.svelte";
  import Segments from "../../lib/viz/Segments.svelte";

  let {
    target,
    level,
    muted,
  }: { target: "volume" | "brightness"; level: number; muted: boolean } = $props();

  let shown = $derived(muted ? 0 : level);
</script>

<div class="row">
  <span class="icon">
    <Icon name={target === "brightness" ? "sun" : muted || level === 0 ? "mute" : "volume"} size={17} />
  </span>
  <!-- Segments flip individually: holding a volume key (≈30 ms repeats)
       only ever toggles the one cell at the edge. -->
  <span class="track">
    <Segments value={shown} height={8} color={muted ? "var(--color-text-muted)" : "var(--color-accent)"} label={target} />
  </span>
  <span class="num pct">{muted ? "Muted" : level}</span>
</div>

<style>
  .row {
    height: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 18px;
  }

  .icon {
    display: flex;
    color: var(--color-text);
  }

  .track {
    flex: 1;
    display: flex;
  }

  .pct {
    min-width: 44px;
    text-align: right;
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-medium);
  }
</style>
