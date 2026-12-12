<script lang="ts">
  // Screen Time tab. Left: Today (total, vs average, limit) and the last
  // 7 days (click a day to filter the list). Right: per-app list for
  // Today | 7 days | the picked day. Real app icons keep their colors;
  // everything else follows the neutral rules (accent = today's bar, the
  // "Now" dot, data fills, the selected toggle).
  import { onMount } from "svelte";
  import Icon from "../../lib/Icon.svelte";
  import AppIcon from "../../lib/AppIcon.svelte";
  import Segments from "../../lib/viz/Segments.svelte";
  import Odometer from "../../lib/viz/Odometer.svelte";
  import { usageApps, MAIN_SHORTCUT, type AppsReport } from "../../lib/ipc";
  import { formatDuration } from "../../lib/format";
  import { screenTime, formatLimit } from "../data/screentime.svelte";

  onMount(() => screenTime.watch());

  const VISIBLE = 6;
  const CELLS = 12;

  let mode = $state<"today" | "week">("today");
  let day = $state<string | null>(null);
  let showAll = $state(false);
  let hovered = $state<number | null>(null);
  let editingLimit = $state(false);

  let today = $derived(screenTime.today);
  let week = $derived(screenTime.week);
  let todayIndex = $derived(week.length - 1);

  // --- Today card --------------------------------------------------------------
  let avg = $derived(screenTime.average);
  let diff = $derived(today.total - avg);
  let top = $derived(today.apps[0]);
  let limit = $derived(screenTime.limit.value);

  let limitText = $derived.by(() => {
    if (!limit) return null;
    const left = limit * 60 - today.total;
    return left >= 0
      ? `${formatDuration(left)} left of ${formatLimit(limit)} limit`
      : `${formatDuration(-left)} over ${formatLimit(limit)} limit`;
  });

  function stepLimit(delta: number) {
    const next = Math.min(16 * 60, Math.max(30, (limit ?? 7 * 60) + delta));
    screenTime.limit.value = next;
  }

  // --- 7 days ------------------------------------------------------------------
  let weekMax = $derived(Math.max(1, ...week.map((d) => d.seconds), avg));
  let avgPct = $derived((avg / weekMax) * 100);
  const dayLabel = (iso: string) => new Date(`${iso}T12:00:00`).toLocaleDateString([], { weekday: "short" });
  const dayLong = (iso: string) =>
    new Date(`${iso}T12:00:00`).toLocaleDateString([], { weekday: "short", month: "short", day: "numeric" });

  function pickDay(i: number) {
    const iso = week[i]?.date;
    if (!iso) return;
    day = day === iso ? null : iso;
    showAll = false;
  }

  let chartNote = $derived.by(() => {
    const d = hovered !== null ? week[hovered] : null;
    if (d) return `${dayLong(d.date)} · ${formatDuration(d.seconds)}`;
    return avg ? `avg ${formatDuration(avg)}/day` : "";
  });

  // --- By app ------------------------------------------------------------------
  // "today" reads the shared live store; other scopes are fetched, and
  // re-fetched on each store refresh so they stay live too.
  let fetched = $state<AppsReport | null>(null);
  let scope = $derived(day ?? (mode === "week" ? "week" : "today"));

  $effect(() => {
    const s = scope;
    void screenTime.serial;
    if (s === "today") {
      fetched = null;
      return;
    }
    let cancelled = false;
    usageApps(s)
      .then((r) => {
        if (!cancelled) fetched = r;
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  });

  let report = $derived(scope === "today" ? today : (fetched ?? { apps: [], total: 0, now: null }));
  let rows = $derived(showAll ? report.apps : report.apps.slice(0, VISIBLE));
  let rowMax = $derived(Math.max(1, report.apps[0]?.seconds ?? 1));
  let live = $derived(scope === "today" || scope === week[todayIndex]?.date || scope === "week");
</script>

<div class="grid">
  <div class="left">
    <section class="card today">
      <div class="row head">
        <span class="label">Today</span>
        {#if limitText}<span class="muted xs">{limitText}</span>{/if}
      </div>

      <div class="total-row">
        <button
          class="total big"
          onclick={() => (editingLimit = !editingLimit)}
          title="Set a daily limit"
          aria-label={`Today ${formatDuration(today.total)}. Set a daily limit`}
        >
          <Odometer value={formatDuration(today.total)} />
        </button>
        {#if avg > 0}
          <span class="muted xs num">{diff >= 0 ? "▲" : "▼"} {formatDuration(Math.abs(diff))} vs avg</span>
        {/if}
      </div>

      {#if editingLimit}
        <div class="row limit">
          <span class="muted xs">Daily limit</span>
          <button class="btn small icon" onclick={() => stepLimit(-30)} aria-label="Less">−</button>
          <span class="num lim">{limit ? formatLimit(limit) : "Off"}</span>
          <button class="btn small icon" onclick={() => stepLimit(30)} aria-label="More">+</button>
          <button class="chip" class:on={!limit} onclick={() => (screenTime.limit.value = null)}>Off</button>
          <button class="btn small ghost" onclick={() => (editingLimit = false)}>Done</button>
        </div>
      {:else}
        <div class="row foot muted xs">
          <span><span class="num">{today.apps.length}</span> app{today.apps.length === 1 ? "" : "s"}</span>
          {#if top}
            <span class="dot-sep">·</span>
            <AppIcon name={top.name} icon={top.icon} size={16} radius={4} />
            <span class="ellip">{top.name}</span>
            <span class="num">{formatDuration(top.seconds)}</span>
          {/if}
        </div>
      {/if}
    </section>

    <section class="card days">
      <div class="row head">
        <span class="label">Last 7 days</span>
        <span class="muted xs num">{chartNote}</span>
      </div>
      <div class="bars" role="group" aria-label="Last 7 days">
        {#if avg > 0}
          <span class="avg-area" aria-hidden="true"><span class="avg" style:bottom={`${avgPct}%`}></span></span>
        {/if}
        {#each week as d, i (d.date)}
          {@const lit = Math.round((d.seconds / weekMax) * CELLS)}
          <button
            class="col"
            class:today={i === todayIndex}
            class:picked={day === d.date}
            class:dim={day !== null && day !== d.date}
            onclick={() => pickDay(i)}
            onpointerenter={() => (hovered = i)}
            onpointerleave={() => (hovered = null)}
            onfocus={() => (hovered = i)}
            onblur={() => (hovered = null)}
            aria-label={`${dayLong(d.date)}: ${formatDuration(d.seconds)}`}
            aria-pressed={day === d.date}
          >
            <span class="cells">
              {#each { length: CELLS } as _, c (c)}
                <i class:on={c < lit || (c === 0 && d.seconds > 0)}></i>
              {/each}
            </span>
            <span class="dl">{dayLabel(d.date)}</span>
          </button>
        {/each}
      </div>
    </section>
  </div>

  <section class="card apps">
    <div class="row head">
      {#if day}
        <span class="label">By app · {dayLong(day)}</span>
        <button class="btn small ghost icon" onclick={() => (day = null)} aria-label="Clear day filter">
          <Icon name="x" size={12} />
        </button>
      {:else}
        <span class="label">By app</span>
        <span class="toggle" role="radiogroup" aria-label="Range">
          <button class="chip" class:on={mode === "today"} role="radio" aria-checked={mode === "today"} onclick={() => ((mode = "today"), (showAll = false))}>Today</button>
          <button class="chip" class:on={mode === "week"} role="radio" aria-checked={mode === "week"} onclick={() => ((mode = "week"), (showAll = false))}>7 days</button>
        </span>
      {/if}
    </div>

    {#if report.apps.length === 0}
      <div class="empty">
        {#if scope === "today"}
          Usage shows up here as you work <span class="kbd">{MAIN_SHORTCUT}</span>
        {:else}
          No usage recorded
        {/if}
      </div>
    {:else}
      <ul class="list" class:scroll={showAll}>
        {#each rows as a (a.key)}
          {@const isNow = live && report.now === a.key}
          <li>
            <AppIcon name={a.name} icon={a.icon} size={24} radius={6} />
            <span class="name">
              <span class="ellip">{a.name}</span>
              {#if isNow}<span class="now"><i></i>Now</span>{/if}
            </span>
            <Segments value={(a.seconds / rowMax) * 100} count={12} height={4} />
            <span class="num t">{formatDuration(a.seconds)}</span>
            <span class="num pct muted">{Math.round((a.seconds / Math.max(1, report.total)) * 100)}%</span>
          </li>
        {/each}
      </ul>
      {#if report.apps.length > VISIBLE}
        <button class="more btn small ghost" onclick={() => (showAll = !showAll)}>
          {showAll ? "Show less" : `Show all (${report.apps.length})`}
        </button>
      {/if}
    {/if}
  </section>
</div>

<style>
  .grid {
    height: 100%;
    display: grid;
    grid-template-columns: 290px 1fr;
    gap: var(--space-grid);
  }

  .left {
    min-height: 0;
    display: grid;
    grid-template-rows: auto 1fr;
    gap: var(--space-grid);
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-height: 0;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .head {
    justify-content: space-between;
    min-height: 22px;
  }

  .xs {
    font-size: var(--font-size-xs);
  }

  .ellip {
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* --- Today --- */
  .total-row {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }

  .total {
    border: none;
    background: none;
    padding: 0;
    color: var(--color-text);
    cursor: pointer;
    border-radius: 6px;
  }

  .total:hover {
    color: var(--color-text);
    text-decoration: underline dotted var(--color-text-muted);
    text-underline-offset: 4px;
  }

  .foot {
    min-width: 0;
  }

  .dot-sep {
    opacity: 0.6;
  }

  .limit .lim {
    min-width: 46px;
    text-align: center;
    font-size: var(--font-size-sm);
  }

  /* --- 7 days --- */
  .bars {
    position: relative;
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 4px;
  }

  .col {
    min-height: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    border: none;
    background: none;
    padding: 0;
    cursor: pointer;
    color: var(--color-text-muted);
    font: inherit;
  }

  .cells {
    flex: 1;
    min-height: 0;
    width: 12px;
    display: flex;
    flex-direction: column-reverse;
    gap: 2px;
  }

  .cells i {
    flex: 1;
    border-radius: 2px;
    background: var(--color-track);
  }

  /* Other days neutral; today is the accent touch. */
  .cells i.on {
    background: var(--color-text-muted);
  }

  .col:hover .cells i.on,
  .col.picked .cells i.on {
    background: var(--color-text);
  }

  .col.today .cells i.on {
    background: var(--color-accent);
  }

  .col.dim {
    opacity: 0.45;
  }

  .dl {
    font-size: 10px;
    line-height: 12px;
  }

  .col.today .dl,
  .col.picked .dl {
    color: var(--color-text);
  }

  /* Faint dotted average line, over the cells area only (the day labels
     take the bottom 16px: 12px line + 4px gap). */
  .avg-area {
    position: absolute;
    inset: 0 0 16px;
    pointer-events: none;
  }

  .avg {
    position: absolute;
    left: 0;
    right: 0;
    border-top: 1px dotted var(--color-text-muted);
    opacity: 0.5;
  }

  /* --- By app --- */
  .apps {
    padding: 10px 12px;
  }

  .toggle {
    display: flex;
    gap: 4px;
  }

  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-height: 0;
  }

  .list.scroll {
    flex: 1;
    padding-right: 4px;
  }

  li {
    height: 26px;
    flex-shrink: 0;
    display: grid;
    grid-template-columns: 24px minmax(0, 1fr) 84px 56px 34px;
    align-items: center;
    gap: 10px;
    font-size: var(--font-size-sm);
  }

  .name {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .now {
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .now i {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--color-accent);
  }

  .t {
    text-align: right;
    font-size: var(--font-size-xs);
  }

  .pct {
    text-align: right;
    font-size: var(--font-size-xs);
  }

  .more {
    align-self: flex-start;
    margin-top: auto;
  }
</style>
