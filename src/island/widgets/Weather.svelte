<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../lib/Icon.svelte";
  import Odometer from "../../lib/viz/Odometer.svelte";
  import Segments from "../../lib/viz/Segments.svelte";
  import DotPlot from "../../lib/viz/DotPlot.svelte";
  import {
    weather,
    weatherPlace,
    weatherUi,
    searchPlaces,
    describe,
    naiveMs,
    formatNaiveHour,
    formatNaiveTime,
    type Place,
  } from "../data/weather.svelte";
  import { ticker } from "../data/focus.svelte";

  let query = $state("");
  let results = $state<Place[]>([]);
  let searchTimer: ReturnType<typeof setTimeout> | null = null;

  onMount(() => {
    void weather.refresh();
    return ticker.subscribe();
  });

  function onQuery() {
    if (searchTimer) clearTimeout(searchTimer);
    searchTimer = setTimeout(async () => {
      results = await searchPlaces(query).catch(() => []);
    }, 300);
  }

  function choose(p: Place) {
    weatherPlace.value = p;
    weatherUi.picking = false;
    query = "";
    results = [];
    weather.data = null;
    void weather.refresh(true);
  }

  const day = (iso: string) => new Date(`${iso}T12:00:00Z`).toLocaleDateString([], { weekday: "short", timeZone: "UTC" });

  let d = $derived(weather.data);
  let now = $derived(d ? describe(d.current.code, d.current.isDay) : null);
  let unit = $derived(d?.unit === "fahrenheit" ? "°F" : "°C");
  let updated = $derived(
    d ? new Date(d.fetchedAt).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }) : ""
  );

  // --- Sun arc --------------------------------------------------------------
  const ARC = { w: 196, h: 62, cx: 98, cy: 56, rx: 84, ry: 44 };
  let sun = $derived.by(() => {
    if (!d || d.daily.length === 0) return null;
    const t = weather.nowNaive(ticker.now);
    const rise = naiveMs(d.daily[0].sunrise);
    const set = naiveMs(d.daily[0].sunset);
    const day = t >= rise && t <= set;
    let f: number;
    if (day) {
      f = (t - rise) / (set - rise);
    } else {
      // Moon: progress through the night (previous sunset → next sunrise).
      const nextRise = t > set ? (d.daily[1] ? naiveMs(d.daily[1].sunrise) : rise + 86_400_000) : rise;
      const prevSet = t > set ? set : set - 86_400_000;
      f = (t - prevSet) / (nextRise - prevSet);
    }
    f = Math.max(0, Math.min(1, f));
    return {
      day,
      x: ARC.cx - ARC.rx * Math.cos(Math.PI * f),
      y: ARC.cy - ARC.ry * Math.sin(Math.PI * f),
      rise: formatNaiveTime(rise),
      set: formatNaiveTime(set),
    };
  });
  const arcPath = `M ${ARC.cx - ARC.rx} ${ARC.cy} A ${ARC.rx} ${ARC.ry} 0 0 1 ${ARC.cx + ARC.rx} ${ARC.cy}`;

  // --- Hourly ---------------------------------------------------------------
  let hours = $derived(d?.hourly ?? []);
  let tMin = $derived(Math.min(...hours.map((h) => h.temp)));
  let tMax = $derived(Math.max(...hours.map((h) => h.temp)));

  // --- 5-day ranges -----------------------------------------------------------
  let weekMin = $derived(d ? Math.min(...d.daily.map((x) => x.min)) : 0);
  let weekMax = $derived(d ? Math.max(...d.daily.map((x) => x.max)) : 1);
  const pct = (v: number) => ((v - weekMin) / Math.max(1, weekMax - weekMin)) * 100;

  const COMPASS = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
</script>

{#if !weatherPlace.value || weatherUi.picking}
  <div class="picker">
    <span class="label">Choose a location</span>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="input" placeholder="Search city…" bind:value={query} oninput={onQuery} autofocus />
    <ul class="scroll">
      {#each results as r (`${r.latitude},${r.longitude}`)}
        <li>
          <button class="result" onclick={() => choose(r)}>
            <b>{r.name}</b>
            <span class="muted">{[r.admin, r.country].filter(Boolean).join(", ")}</span>
          </button>
        </li>
      {/each}
    </ul>
    <div class="picker-foot">
      {#if weatherPlace.value}
        <button class="btn small ghost" onclick={() => (weatherUi.picking = false)}>Cancel</button>
      {/if}
      <span class="muted credit">Weather data by Open-Meteo.com</span>
    </div>
  </div>
{:else if d && now}
  <div class="grid">
    <!-- Hero + sun arc -->
    <section class="card hero">
      <span class="label" class:live={!!weather.alert}>{weatherPlace.value.name}</span>
      <div class="top">
        <span class="wx-icon"><Icon name={now.icon} size={30} stroke={1.5} /></span>
        <span class="temp"><Odometer value={Math.round(d.current.temp)} /><small>{unit}</small></span>
      </div>
      <span class="cond">{now.label} · <span class="muted">feels <span class="num">{Math.round(d.current.feels)}°</span></span></span>
      {#if sun}
        <div class="arc">
          <svg width={ARC.w} height={ARC.h} aria-hidden="true">
            <path d={arcPath} class="track" />
            <line x1="4" y1={ARC.cy} x2={ARC.w - 4} y2={ARC.cy} class="horizon" />
            {#if sun.day}
              <circle cx={sun.x} cy={sun.y} r="5" class="sun" />
            {:else}
              <circle cx={sun.x} cy={sun.y} r="4" class="moon" />
            {/if}
          </svg>
          <div class="arc-times num"><span>{sun.rise}</span><span>{sun.set}</span></div>
        </div>
      {/if}
      <span class="updated muted">Updated <span class="num">{updated}</span>{weather.loading ? " · refreshing" : ""}</span>
    </section>

    <!-- Hourly dot plot + precip row + stats -->
    <section class="card mid">
      <div class="row-head">
        <span class="label">Next 12 hours</span>
        <span class="muted range num">{Math.round(tMin)}° – {Math.round(tMax)}°</span>
      </div>
      <DotPlot
        values={hours.map((h) => h.temp - tMin + 0.5)}
        capacity={hours.length}
        max={tMax - tMin + 0.5}
        rows={6}
        height={50}
        mode="point"
        highlight={0}
      />
      <div class="precip" style:--cols={hours.length}>
        {#each hours as h, i (h.time)}
          {@const lit = Math.round(h.precip / 25)}
          <div class="pcol" class:now={i === 0} title={`${h.precip}% chance of rain`}>
            <span class="pbar">
              {#each [3, 2, 1, 0] as c (c)}<i class:on={c < lit}></i>{/each}
            </span>
            <span class="ph num">{i === 0 ? "Now" : i % 3 === 0 ? formatNaiveHour(naiveMs(h.time)) : ""}</span>
          </div>
        {/each}
      </div>
      <div class="stats">
        <div class="stat">
          <span class="sk">Humidity</span>
          <Segments value={d.current.humidity} count={10} height={5} />
          <span class="sv num">{d.current.humidity}%</span>
        </div>
        <div class="stat">
          <span class="sk">
            Wind
            <span class="arrow" style:transform={`rotate(${d.current.windDir + 180}deg)`} title={`From ${COMPASS[Math.round(d.current.windDir / 45) % 8]}`}>↑</span>
          </span>
          <Segments value={Math.min(100, (d.current.wind / 60) * 100)} count={10} height={5} />
          <span class="sv num">{Math.round(d.current.wind)} km/h</span>
        </div>
        <div class="stat">
          <span class="sk">UV</span>
          <Segments value={Math.min(100, (d.current.uv / 11) * 100)} count={10} height={5} />
          <span class="sv num">{d.current.uv.toFixed(0)}</span>
        </div>
      </div>
    </section>

    <!-- 5-day range capsules -->
    <section class="card week">
      <span class="label">5 days</span>
      <ol class="days">
        {#each d.daily as dd, i (dd.date)}
          <li>
            <span class="dname">{i === 0 ? "Today" : day(dd.date)}</span>
            <Icon name={describe(dd.code).icon} size={14} />
            <span class="lo num muted">{Math.round(dd.min)}°</span>
            <Segments
              from={pct(dd.min)}
              value={pct(dd.max)}
              count={14}
              height={6}
              color={i === 0 ? "var(--color-accent)" : "color-mix(in srgb, var(--color-text) 55%, transparent)"}
            />
            <span class="hi num">{Math.round(dd.max)}°</span>
          </li>
        {/each}
      </ol>
    </section>
  </div>
{:else if weather.error}
  <div class="empty">
    <Icon name="cloud" size={18} />
    {weather.error}
    <button class="btn small" onclick={() => weather.refresh(true)}>Retry</button>
  </div>
{:else}
  <div class="empty"><Icon name="cloud" size={18} />Loading weather…</div>
{/if}

<style>
  .picker {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 360px;
    margin: 0 auto;
  }

  ul,
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .picker ul {
    flex: 1;
  }

  .picker-foot {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .result {
    width: 100%;
    display: flex;
    gap: 8px;
    align-items: baseline;
    padding: 6px 10px;
    border: none;
    border-radius: 10px;
    background: none;
    color: inherit;
    font: inherit;
    font-size: var(--font-size-sm);
    text-align: left;
    cursor: pointer;
  }

  .result:hover {
    background: var(--color-card);
  }

  .credit {
    font-size: var(--font-size-xs);
  }

  .grid {
    height: 100%;
    display: grid;
    grid-template-columns: 214px 1fr 220px;
    gap: var(--space-grid);
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  /* Hero */
  .top {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .temp {
    font-family: var(--font-mono);
    font-size: 36px;
    font-weight: 600;
    letter-spacing: -0.04em;
    line-height: 1;
    display: inline-flex;
    align-items: flex-start;
  }

  .temp small {
    font-family: var(--font-family);
    font-size: 0.38em;
    color: var(--color-text-muted);
    margin-left: 2px;
    letter-spacing: 0;
  }

  .cond {
    font-size: var(--font-size-sm);
  }

  .arc {
    margin-top: auto;
  }

  .arc svg {
    display: block;
    overflow: visible;
  }

  .track {
    fill: none;
    stroke: color-mix(in srgb, var(--color-text) 30%, transparent);
    stroke-width: 1.5;
    stroke-dasharray: 0.1 5;
    stroke-linecap: round;
  }

  .horizon {
    stroke: var(--color-border);
    stroke-width: 1;
  }

  .sun {
    fill: var(--color-accent);
  }

  .moon {
    fill: var(--color-text);
  }

  .arc-times {
    display: flex;
    justify-content: space-between;
    font-size: 10px;
    color: var(--color-text-muted);
    margin-top: 2px;
  }

  .updated {
    font-size: 10px;
  }

  /* Hourly */
  .row-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .range {
    font-size: var(--font-size-xs);
  }

  .precip {
    display: grid;
    grid-template-columns: repeat(var(--cols), 1fr);
  }

  .pcol {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
  }

  .pbar {
    display: flex;
    flex-direction: column;
    gap: 1.5px;
  }

  .pbar i {
    width: 8px;
    height: 3px;
    border-radius: 1px;
    background: var(--color-track);
  }

  .pbar i.on {
    background: var(--color-accent);
  }

  .ph {
    font-size: 9px;
    color: var(--color-text-muted);
    height: 11px;
    white-space: nowrap;
  }

  .pcol.now .ph {
    color: var(--color-accent);
    font-family: var(--font-family);
  }

  .stats {
    margin-top: auto;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-sm);
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .sk {
    font-size: 10px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--color-text-muted);
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .arrow {
    display: inline-block;
    color: var(--color-text-muted);
    font-size: 11px;
    line-height: 1;
  }

  .sv {
    font-size: var(--font-size-xs);
  }

  /* Week */
  .days {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }

  .days li {
    display: grid;
    grid-template-columns: 38px 16px 28px 1fr 28px;
    align-items: center;
    gap: 6px;
    font-size: var(--font-size-xs);
  }

  .dname {
    color: var(--color-text-muted);
  }

  .days li:first-child .dname {
    color: var(--color-text);
    font-weight: var(--font-weight-medium);
  }

  .lo {
    text-align: right;
  }
</style>
