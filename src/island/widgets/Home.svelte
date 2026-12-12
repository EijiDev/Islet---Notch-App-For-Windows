<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../lib/Icon.svelte";
  import Segments from "../../lib/viz/Segments.svelte";
  import Odometer from "../../lib/viz/Odometer.svelte";
  import Dial from "../../lib/viz/Dial.svelte";
  import { nav, type TabId } from "../nav.svelte";
  import { system } from "../data/system.svelte";
  import { clipboard } from "../data/clipboard.svelte";
  import { notes, noteTitle } from "../data/notes.svelte";
  import { weather, weatherPlace, describe } from "../data/weather.svelte";
  import { focus, ticker, remaining, start, pause, pomodoroDone, pomodoroLabel } from "../data/focus.svelte";
  import AppIcon from "../../lib/AppIcon.svelte";
  import { screenTime } from "../data/screentime.svelte";
  import { formatClock, formatDuration, timeAgo } from "../../lib/format";

  onMount(() => {
    const unsubSystem = system.subscribe();
    const unsubTick = ticker.subscribe();
    void weather.refresh();
    return () => {
      unsubSystem();
      unsubTick();
    };
  });

  let s = $derived(system.latest);
  let usageTotal = $derived(screenTime.today.total);
  let usageTop = $derived(screenTime.today.apps.slice(0, 3));
  let weekMax = $derived(Math.max(1, ...screenTime.week.map((d) => d.seconds)));
  const SPARK_CELLS = 5;
  let p = $derived(focus.value.pomodoro);
  let pomoLeft = $derived(remaining(p.timer, ticker.now));
  let running = $derived(p.timer.endsAt !== null);
  let latestClip = $derived(clipboard.entries[0]);
  let firstNote = $derived(notes.value[0]);
  let w = $derived(weather.data);

  let meters = $derived([
    { k: "CPU", v: s?.cpu ?? 0 },
    { k: "RAM", v: s ? (s.memUsed / s.memTotal) * 100 : 0 },
    { k: "DISK", v: s && s.diskTotal ? (s.diskUsed / s.diskTotal) * 100 : 0 },
  ]);

  function keyGo(e: KeyboardEvent, tab: TabId) {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      nav.go(tab);
    }
  }
</script>

{#snippet tile(tab: TabId, label: string, live: boolean, body: import("svelte").Snippet)}
  <div class="card tile" role="button" tabindex="0" onclick={() => nav.go(tab)} onkeydown={(e) => keyGo(e, tab)}>
    <span class="label" class:live>{label}</span>
    {@render body()}
  </div>
{/snippet}

{#snippet screenTimeBody()}
  <div class="st-head">
    <span class="big"><Odometer value={formatDuration(usageTotal)} /></span>
    <span class="spark" aria-hidden="true">
      {#each screenTime.week as d, i (d.date)}
        {@const lit = Math.round((d.seconds / weekMax) * SPARK_CELLS)}
        <span class="spark-col" class:today={i === screenTime.week.length - 1}>
          {#each { length: SPARK_CELLS } as _, c (c)}<i class:on={c < lit || (c === 0 && d.seconds > 0)}></i>{/each}
        </span>
      {/each}
    </span>
  </div>
  {#if usageTop.length}
    <span class="st-apps">
      {#each usageTop as a (a.key)}
        <span class="st-app" title={a.name}>
          <AppIcon name={a.name} icon={a.icon} size={16} radius={4} />
          <span class="num">{formatDuration(a.seconds)}</span>
        </span>
      {/each}
    </span>
  {:else}
    <span class="muted sub">Tracking starts now</span>
  {/if}
{/snippet}

{#snippet meterBody()}
  <div class="meters">
    {#each meters as m (m.k)}
      <div class="meter">
        <span class="mk">{m.k}</span>
        <Segments value={m.v} count={16} height={7} />
        <span class="mv num">{Math.round(m.v)}</span>
      </div>
    {/each}
  </div>
{/snippet}

{#snippet weatherBody()}
  {#if w}
    {@const d = describe(w.current.code, w.current.isDay)}
    <div class="wx">
      <span class="wx-icon"><Icon name={d.icon} size={26} stroke={1.5} /></span>
      <span class="big"><Odometer value={`${Math.round(w.current.temp)}°`} /></span>
    </div>
    <span class="muted sub">{d.label} · {weatherPlace.value?.name}</span>
  {:else if !weatherPlace.value}
    <span class="muted sub">Set a location in Weather</span>
  {:else}
    <span class="muted sub">Loading…</span>
  {/if}
{/snippet}

{#snippet focusBody()}
  <div class="focus">
    <Dial fraction={pomoLeft / p.timer.durationMs} size={58}>
      <button
        class="dial-btn"
        onclick={(e) => {
          e.stopPropagation();
          if (running) pause(p.timer);
          else start(p.timer, pomodoroDone);
        }}
        aria-label={running ? "Pause" : "Start"}
      >
        <Icon name={running ? "pause" : "play"} size={13} />
      </button>
    </Dial>
    <div class="focus-text">
      <span class="big">{formatClock(pomoLeft)}</span>
      <span class="muted sub">{pomodoroLabel(p.phase)} · {(p.round % 4) + 1}/4</span>
    </div>
  </div>
{/snippet}

{#snippet clipBody()}
  {#if latestClip}
    {#if latestClip.kind === "image"}
      <img src={latestClip.thumb} alt="" />
    {:else}
      <span class="clip well">{latestClip.text}</span>
    {/if}
    <span class="muted sub"><span class="num">{clipboard.entries.length}</span> items · {timeAgo(latestClip.ts)}</span>
  {:else}
    <span class="muted sub">Nothing copied yet <span class="kbd">Ctrl+C</span></span>
  {/if}
{/snippet}

{#snippet notesBody()}
  {#if firstNote}
    <span class="note-title">{noteTitle(firstNote)}</span>
    <span class="muted sub"><span class="num">{notes.value.length}</span> note{notes.value.length === 1 ? "" : "s"} · {timeAgo(firstNote.updated)}</span>
  {:else}
    <span class="muted sub">Jot something down</span>
  {/if}
{/snippet}

<div class="grid">
  {@render tile("stats", "Screen time", false, screenTimeBody)}
  {@render tile("system", "System", true, meterBody)}
  {@render tile("weather", "Weather", !!weather.alert, weatherBody)}
  {@render tile("focus", "Timers", running, focusBody)}
  {@render tile("clipboard", "Clipboard", false, clipBody)}
  {@render tile("notes", "Notes", false, notesBody)}
</div>

<style>
  .st-head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 8px;
  }

  /* Mini 7-day sparkline: neutral days, today in the accent. */
  .spark {
    display: flex;
    gap: 3px;
    height: 24px;
    padding-bottom: 3px;
  }

  .spark-col {
    width: 4px;
    display: flex;
    flex-direction: column-reverse;
    gap: 1px;
  }

  .spark-col i {
    flex: 1;
    border-radius: 1px;
    background: var(--color-track);
  }

  .spark-col i.on {
    background: var(--color-text-muted);
  }

  .spark-col.today i.on {
    background: var(--color-accent);
  }

  .st-apps {
    margin-top: auto;
    display: flex;
    gap: 12px;
    min-width: 0;
    overflow: hidden;
  }

  .st-app {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    white-space: nowrap;
  }

  .grid {
    height: 100%;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    grid-template-rows: repeat(2, 1fr);
    gap: var(--space-grid);
  }

  .tile {
    display: flex;
    flex-direction: column;
    gap: 6px;
    cursor: pointer;
    overflow: hidden;
    padding: 10px var(--space-md);
    transition:
      transform var(--press-ms) ease-out,
      background-color 140ms;
  }

  .tile:hover {
    background: var(--color-hover);
  }

  .sub {
    font-size: var(--font-size-xs);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-top: auto;
  }

  .sub .kbd {
    margin-left: 4px;
    vertical-align: middle;
  }

  .meters {
    display: flex;
    flex-direction: column;
    gap: 7px;
    margin-top: 4px;
  }

  .meter {
    display: grid;
    grid-template-columns: 34px 1fr 26px;
    align-items: center;
    gap: 8px;
  }

  .mk {
    font-size: 10px;
    letter-spacing: 0.08em;
    color: var(--color-text-muted);
  }

  .mv {
    font-size: var(--font-size-xs);
    text-align: right;
  }

  .wx {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
  }

  .focus {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    flex: 1;
  }

  .focus-text {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .focus-text .sub {
    margin-top: 0;
  }

  .dial-btn {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: none;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color-accent);
    color: var(--color-on-accent);
    cursor: pointer;
  }

  .clip {
    font-size: var(--font-size-xs);
    font-family: var(--font-mono);
    padding: 6px 8px;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    word-break: break-all;
  }

  .note-title {
    font-size: var(--font-size-sm);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    word-break: break-word;
  }

  img {
    height: 40px;
    max-width: 100%;
    object-fit: cover;
    border-radius: 6px;
    align-self: flex-start;
  }
</style>
