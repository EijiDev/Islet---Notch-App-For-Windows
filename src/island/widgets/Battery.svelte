<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../lib/Icon.svelte";
  import Segments from "../../lib/viz/Segments.svelte";
  import Odometer from "../../lib/viz/Odometer.svelte";
  import { getBatteryDetails, type BatteryDetails } from "../../lib/ipc";
  import { formatDuration } from "../../lib/format";

  let b = $state<BatteryDetails | null>(null);
  let error = $state(false);

  async function load() {
    try {
      b = await getBatteryDetails();
      error = false;
    } catch {
      error = true;
    }
  }

  onMount(() => {
    void load();
    const t = setInterval(load, 5000);
    return () => clearInterval(t);
  });

  const wh = (mwh: number | null) => (mwh === null ? "–" : `${(mwh / 1000).toFixed(1)} Wh`);
  const watts = (mw: number | null) => (mw === null ? "–" : `${(Math.abs(mw) / 1000).toFixed(1)}`);

  let status = $derived.by(() => {
    if (!b) return "";
    if (b.charging) return "Charging";
    if (b.acOnline) return "Plugged in, not charging";
    return "On battery";
  });
</script>

{#if error}
  <div class="empty"><Icon name="battery" size={18} />Battery information isn't available.</div>
{:else if b && !b.present}
  <div class="empty"><Icon name="bolt" size={18} />No battery detected. This PC runs on AC power.</div>
{:else if b}
  <div class="grid">
    <section class="card hero">
      <span class="label" class:live={b.charging}>Charge</span>
      <span class="huge"><Odometer value={Math.round(b.percent ?? 0)} /><small>%</small></span>
      <Segments value={b.percent ?? 0} height={10} />
      <span class="state">
        {#if b.charging}<span><Icon name="bolt" size={13} /></span>{/if}
        {status}
        <span class="muted">
          {#if b.charging && b.secondsToFull !== null}
            · full in <span class="num">{formatDuration(b.secondsToFull)}</span>
          {:else if !b.acOnline && b.secondsRemaining !== null}
            · <span class="num">{formatDuration(b.secondsRemaining)}</span> left
          {:else if !b.acOnline}
            · estimating…
          {/if}
        </span>
      </span>
    </section>

    <section class="card stat">
      <span class="label">Health</span>
      <span class="big">{b.healthPercent !== null ? Math.round(b.healthPercent) : "–"}<small>%</small></span>
      <span class="muted sub">of original capacity</span>
      <div class="foot"><Segments value={b.healthPercent ?? 0} height={6} count={12} /></div>
    </section>

    <section class="card stat">
      <span class="label">{b.rateMw !== null && b.rateMw < 0 ? "Discharge" : "Charge rate"}</span>
      <span class="big">{watts(b.rateMw)}<small>W</small></span>
      <span class="muted sub">right now</span>
    </section>

    <section class="card stat">
      <span class="label">Capacity</span>
      <dl class="well">
        <dt class="muted">Now</dt><dd class="num">{wh(b.remainingMwh)}</dd>
        <dt class="muted">Full</dt><dd class="num">{wh(b.fullMwh)}</dd>
        <dt class="muted">Design</dt><dd class="num">{wh(b.designMwh)}</dd>
      </dl>
    </section>
  </div>
{/if}

<style>
  .grid {
    height: 100%;
    display: grid;
    grid-template-columns: 1.6fr 1fr 1fr 1.1fr;
    gap: var(--space-grid);
  }

  .hero,
  .stat {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .huge {
    font-family: var(--font-mono);
    font-size: 48px;
    font-weight: 600;
    letter-spacing: -0.04em;
    line-height: 1;
    margin-top: auto;
  }

  .state {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-medium);
  }

  .state .muted {
    font-weight: 400;
  }

  small {
    font-family: var(--font-family);
    font-size: 0.45em;
    color: var(--color-text-muted);
    margin-left: 2px;
    letter-spacing: 0;
  }

  .sub {
    font-size: var(--font-size-xs);
  }

  .foot {
    margin-top: auto;
  }

  dl {
    margin: auto 0 0;
    padding: 8px 10px;
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 6px 10px;
    font-size: var(--font-size-sm);
  }

  dd {
    margin: 0;
    text-align: right;
  }
</style>
