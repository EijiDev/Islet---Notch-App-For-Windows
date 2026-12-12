<script lang="ts">
  import { onMount } from "svelte";
  import Segments from "../../lib/viz/Segments.svelte";
  import DotPlot from "../../lib/viz/DotPlot.svelte";
  import Odometer from "../../lib/viz/Odometer.svelte";
  import { system } from "../data/system.svelte";
  import { formatBytes, formatRate } from "../../lib/format";

  onMount(() => system.subscribe());

  // Dot plots show the last 30 s; the 60-sample history is kept for Stats.
  const COLS = 30;
  const tail = (a: number[]) => a.slice(-COLS);

  let s = $derived(system.latest);
  let mem = $derived(s ? (s.memUsed / s.memTotal) * 100 : 0);
  let disk = $derived(s && s.diskTotal ? (s.diskUsed / s.diskTotal) * 100 : 0);
  let rx = $derived(tail(system.rx));
  let tx = $derived(tail(system.tx));
  let netPeak = $derived(Math.max(1024, ...rx, ...tx));
</script>

<div class="grid">
  <div class="card stat">
    <span class="label live">CPU</span>
    <span class="big"><Odometer value={s ? Math.round(s.cpu) : 0} /><small>%</small></span>
    <Segments value={s?.cpu ?? 0} height={6} />
    <DotPlot values={tail(system.cpu)} capacity={COLS} max={100} rows={6} height={40} />
  </div>

  <div class="card stat">
    <span class="label">Memory</span>
    <span class="big"><Odometer value={Math.round(mem)} /><small>%</small></span>
    <Segments value={mem} height={6} />
    <span class="sub muted num">{s ? `${formatBytes(s.memUsed)} / ${formatBytes(s.memTotal, 0)}` : ""}</span>
    <DotPlot values={tail(system.mem)} capacity={COLS} max={100} rows={6} height={40} mode="point" />
  </div>

  <div class="card stat">
    <span class="label">GPU</span>
    {#if s && s.gpu !== null}
      <span class="big"><Odometer value={Math.round(s.gpu)} /><small>%</small></span>
      <Segments value={s.gpu} height={6} />
      <span class="sub muted">3D engine</span>
      <DotPlot values={tail(system.gpu)} capacity={COLS} max={100} rows={6} height={40} />
    {:else}
      <span class="big">–</span>
      <span class="sub muted">Counter unavailable</span>
    {/if}
  </div>

  <div class="card stat">
    <span class="label">Disk</span>
    <span class="big"><Odometer value={Math.round(disk)} /><small>%</small></span>
    <Segments value={disk} height={6} />
    <span class="sub muted num">{s ? `${formatBytes(s.diskTotal - s.diskUsed, 0)} free` : ""}</span>
    <div class="well disk-detail">
      <span class="muted">Used</span>
      <span class="num">{s ? formatBytes(s.diskUsed, 0) : "–"}</span>
      <span class="muted">Total</span>
      <span class="num">{s ? formatBytes(s.diskTotal, 0) : "–"}</span>
    </div>
  </div>

  <div class="card stat">
    <span class="label live">Network</span>
    <span class="rate num"><span class="muted">↓</span> {s ? formatRate(s.netRx) : "–"}</span>
    <span class="rate num"><span class="muted">↑</span> {s ? formatRate(s.netTx) : "–"}</span>
    <div class="plots">
      <DotPlot values={rx} capacity={COLS} max={netPeak} rows={4} height={26} />
      <DotPlot values={tx} capacity={COLS} max={netPeak} rows={4} height={26} color="var(--color-text-muted)" />
    </div>
  </div>
</div>

<style>
  .grid {
    height: 100%;
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: var(--space-grid);
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 7px;
    min-width: 0;
  }

  .stat > :global(.plot:last-child),
  .plots,
  .disk-detail {
    margin-top: auto;
  }

  small {
    font-family: var(--font-family);
    font-size: 0.5em;
    color: var(--color-text-muted);
    margin-left: 2px;
  }

  .sub {
    font-size: var(--font-size-xs);
  }

  .rate {
    font-size: var(--font-size-sm);
  }

  .plots {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .disk-detail {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 8px;
    padding: 6px 8px;
    font-size: var(--font-size-xs);
  }

  .disk-detail .num {
    text-align: right;
  }
</style>
