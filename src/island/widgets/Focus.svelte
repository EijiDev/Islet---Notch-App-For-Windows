<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../lib/Icon.svelte";
  import Dial from "../../lib/viz/Dial.svelte";
  import Segments from "../../lib/viz/Segments.svelte";
  import { formatClock } from "../../lib/format";
  import {
    focus,
    ticker,
    remaining,
    start,
    pause,
    reset,
    pomodoroDone,
    setPomodoroPhase,
    stopwatchElapsed,
    stopwatchToggle,
    stopwatchLap,
    stopwatchReset,
    addTimer,
    removeTimer,
    timerDone,
    type PomodoroPhase,
  } from "../data/focus.svelte";

  onMount(() => ticker.subscribe());

  let p = $derived(focus.value.pomodoro);
  let sw = $derived(focus.value.stopwatch);
  let pomoLeft = $derived(remaining(p.timer, ticker.now));
  let pomoRunning = $derived(p.timer.endsAt !== null);
  let anyTimer = $derived(focus.value.timers.some((t) => t.endsAt !== null));

  let newLabel = $state("");
  let newMinutes = $state(10);

  const phases: [PomodoroPhase, string][] = [
    ["focus", "Focus"],
    ["short", "Short"],
    ["long", "Long"],
  ];

  function create() {
    const minutes = Math.max(1, Math.min(600, Math.round(newMinutes) || 1));
    const t = addTimer(newLabel.trim(), minutes);
    start(t, () => timerDone(t.id));
    newLabel = "";
  }
</script>

<div class="grid">
  <!-- Pomodoro: 60-tick dial that depletes -->
  <section class="card col">
    <div class="head">
      <span class="label" class:live={pomoRunning}>Pomodoro</span>
      <span class="dots" title="Completed focus sessions this cycle">
        {#each [0, 1, 2, 3] as i (i)}
          <span class="dot" class:done={i < p.round % 4}></span>
        {/each}
      </span>
    </div>
    <div class="pomo">
      <Dial fraction={pomoLeft / p.timer.durationMs} size={124}>
        <span class="dial-time num">{formatClock(pomoLeft)}</span>
        <span class="dial-phase">{phases.find(([id]) => id === p.phase)?.[1]}</span>
      </Dial>
      <div class="pomo-side">
        {#each phases as [id, label] (id)}
          <button class="chip" class:on={p.phase === id} onclick={() => setPomodoroPhase(id)}>{label}</button>
        {/each}
        <div class="controls">
          {#if !pomoRunning}
            <button class="btn icon primary" onclick={() => start(p.timer, pomodoroDone)} aria-label="Start">
              <Icon name="play" size={13} />
            </button>
          {:else}
            <button class="btn icon" onclick={() => pause(p.timer)} aria-label="Pause"><Icon name="pause" size={13} /></button>
          {/if}
          <button class="btn icon ghost" onclick={() => reset(p.timer)} aria-label="Reset"><Icon name="reset" size={14} /></button>
        </div>
      </div>
    </div>
  </section>

  <!-- Stopwatch -->
  <section class="card col">
    <span class="label" class:live={sw.startedAt !== null}>Stopwatch</span>
    <span class="clock num">{formatClock(stopwatchElapsed(ticker.now), true)}</span>
    <div class="controls">
      <button class="btn" onclick={stopwatchToggle}>
        <Icon name={sw.startedAt === null ? "play" : "pause"} size={13} />
        {sw.startedAt === null ? "Start" : "Stop"}
      </button>
      <button class="btn icon ghost" onclick={stopwatchLap} disabled={sw.startedAt === null} aria-label="Lap">
        <Icon name="flag" size={14} />
      </button>
      <button class="btn icon ghost" onclick={stopwatchReset} aria-label="Reset"><Icon name="reset" size={14} /></button>
    </div>
    <ol class="laps well scroll">
      {#each sw.laps as lap, i (i)}
        <li class="num"><span class="muted">Lap {sw.laps.length - i}</span> {formatClock(lap, true)}</li>
      {:else}
        <li class="empty-line muted">Laps show up here</li>
      {/each}
    </ol>
  </section>

  <!-- Custom timers -->
  <section class="card col">
    <span class="label" class:live={anyTimer}>Timers</span>
    <form
      class="add"
      onsubmit={(e) => {
        e.preventDefault();
        create();
      }}
    >
      <input class="input" placeholder="Label" bind:value={newLabel} />
      <input class="input min" type="number" min="1" max="600" bind:value={newMinutes} aria-label="Minutes" />
      <button class="btn icon" type="submit" aria-label="Add timer"><Icon name="plus" size={14} /></button>
    </form>
    <div class="presets">
      {#each [1, 5, 15, 30] as m (m)}
        <button
          class="chip num"
          onclick={() => {
            newMinutes = m;
            create();
          }}>{m}m</button
        >
      {/each}
    </div>
    <ul class="timers scroll">
      {#each focus.value.timers as t (t.id)}
        {@const left = remaining(t, ticker.now)}
        <li class="well">
          <div class="tmain">
            <div class="trow">
              <span class="tlabel">{t.label}</span>
              <span class="num">{formatClock(left)}</span>
            </div>
            <Segments value={(left / t.durationMs) * 100} count={24} height={4} />
          </div>
          {#if t.endsAt === null}
            <button class="btn small icon ghost" onclick={() => start(t, () => timerDone(t.id))} aria-label="Start">
              <Icon name="play" size={12} />
            </button>
          {:else}
            <button class="btn small icon ghost" onclick={() => pause(t)} aria-label="Pause"><Icon name="pause" size={12} /></button>
          {/if}
          <button class="btn small icon ghost" onclick={() => removeTimer(t.id)} aria-label="Remove"><Icon name="x" size={12} /></button>
        </li>
      {:else}
        <li class="empty-line muted">No timers yet · pick a preset</li>
      {/each}
    </ul>
  </section>
</div>

<style>
  .grid {
    height: 100%;
    display: grid;
    grid-template-columns: 1.15fr 0.9fr 1.2fr;
    gap: var(--space-grid);
  }

  .col {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .dots {
    display: flex;
    gap: 4px;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--color-track);
  }

  .dot.done {
    background: var(--color-accent);
  }

  .pomo {
    flex: 1;
    display: flex;
    align-items: center;
    gap: var(--space-md);
  }

  .dial-time {
    font-size: 22px;
    font-weight: 600;
    letter-spacing: -0.03em;
  }

  .dial-phase {
    font-size: 10px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--color-text-muted);
  }

  .pomo-side {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
  }

  .pomo-side .controls {
    margin-top: 6px;
  }

  .presets {
    display: flex;
    gap: 4px;
  }

  .clock {
    font-size: 28px;
    font-weight: 600;
    letter-spacing: -0.03em;
    line-height: 1.1;
  }

  .controls {
    display: flex;
    gap: 4px;
  }

  .laps,
  .timers {
    list-style: none;
    margin: 0;
    flex: 1;
    min-height: 0;
    font-size: var(--font-size-xs);
  }

  .laps {
    padding: 4px 8px;
  }

  .laps li {
    display: flex;
    justify-content: space-between;
    padding: 2px 0;
  }

  .laps li.empty-line,
  .timers li.empty-line {
    display: block;
    text-align: center;
    padding: 8px 0;
    font-family: var(--font-family);
    font-size: var(--font-size-xs);
  }

  .add {
    display: flex;
    gap: 4px;
  }

  .add .input {
    flex: 1;
    height: 28px;
  }

  .add .min {
    flex: 0 0 56px;
    padding: 0 8px;
  }

  .timers {
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .timers li {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 6px 4px 6px 10px;
    font-size: var(--font-size-sm);
  }

  .tmain {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .trow {
    display: flex;
    gap: 6px;
  }

  .tlabel {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
