<script lang="ts">
  import Icon from "../../lib/Icon.svelte";

  let { acOnline, percent }: { acOnline: boolean; percent: number | null } = $props();

  let cells = $derived(percent === null ? 0 : Math.max(1, Math.ceil(percent / 20)));
</script>

<div class="row" class:on={acOnline}>
  <span class="icon">
    <Icon name={acOnline ? "bolt" : "plug"} size={18} />
  </span>
  <span class="label">{acOnline ? "Charging" : "On battery"}</span>
  {#if percent !== null}
    <span class="cells" aria-label={`${percent}%`}>
      {#each { length: 5 } as _, i (i)}
        <i class:lit={i < cells} class:filling={acOnline && i === cells - 1 && percent < 100}></i>
      {/each}
    </span>
    <span class="pct num">{percent}%</span>
  {/if}
</div>

<style>
  .row {
    --tone: var(--color-text);
    height: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 18px;
  }

  .row.on {
    --tone: var(--accent-charging);
  }

  .icon {
    color: var(--color-text-muted);
    display: flex;
  }

  .on .icon {
    color: var(--tone);
  }

  .label {
    flex: 1;
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
  }

  .cells {
    display: flex;
    gap: 2px;
  }

  .cells i {
    width: 7px;
    height: 14px;
    border-radius: 2px;
    background: var(--color-track);
  }

  .cells i:first-child {
    border-radius: 4px 2px 2px 4px;
  }

  .cells i:last-child {
    border-radius: 2px 4px 4px 2px;
  }

  .cells i.lit {
    background: var(--tone);
  }

  .cells i.filling {
    animation: fill 1.4s ease-in-out infinite;
  }

  @keyframes fill {
    50% {
      opacity: 0.35;
    }
  }

  .pct {
    font-size: var(--font-size-md);
    font-weight: 600;
    min-width: 42px;
    text-align: right;
  }

  @media (prefers-reduced-motion: reduce) {
    .cells i.filling {
      animation: none;
    }
  }
</style>
