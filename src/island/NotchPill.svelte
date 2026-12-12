<script lang="ts">
  // Collapsed notch content in a split layout: one glyph left of center,
  // one value right of center, an empty "camera" gap between them, like a
  // real notch. Modes, in priority order:
  //   rain alert > running timer > charging > media > weather (if Weather
  //   was the last tab) > time.
  //
  // The content reports `sideWidth` (the wider of its two sides); the
  // island sizes the notch from that, so the shape springs to fit whatever
  // is showing. Idle cost: the clock re-renders once a minute; the 100 ms
  // ticker only runs while a countdown is actually running.
  import Icon from "../lib/Icon.svelte";
  import { formatClock } from "../lib/format";
  import { battery } from "./data/battery.svelte";
  import { focus, ticker, remaining } from "./data/focus.svelte";
  import { weather, weatherPlace, describe } from "./data/weather.svelte";
  import { media } from "./data/media.svelte";
  import { nav } from "./nav.svelte";

  let {
    mediaMode = false,
    sideWidth = $bindable(0),
    live = $bindable(false),
  }: { mediaMode?: boolean; sideWidth?: number; live?: boolean } = $props();

  // Wall clock, aligned to minute boundaries.
  let clock = $state(Date.now());
  $effect(() => {
    let t: ReturnType<typeof setTimeout>;
    const arm = () => {
      t = setTimeout(() => {
        clock = Date.now();
        arm();
      }, 60_000 - (Date.now() % 60_000) + 20);
    };
    arm();
    return () => clearTimeout(t);
  });

  // The soonest-ending running countdown (pomodoro or custom timer).
  let countdown = $derived.by(() => {
    const f = focus.value;
    const all = [f.pomodoro.timer, ...f.timers].filter((c) => c.endsAt !== null);
    return all.sort((a, b) => a.endsAt! - b.endsAt!)[0] ?? null;
  });

  $effect(() => {
    if (countdown) return ticker.subscribe();
  });

  let alert = $derived(weather.alert);
  let w = $derived(weather.data);
  let m = $derived(media.state);

  let mode = $derived.by(() => {
    if (alert) return "rain" as const;
    if (countdown) return "timer" as const;
    if (battery.charging) return "charging" as const;
    if (mediaMode && m?.active) return "media" as const;
    if (nav.active === "weather" && w) return "weather" as const;
    return "time" as const;
  });

  // Anything but the idle clock is a live activity: the notch widens for it.
  $effect(() => {
    live = mode !== "time";
  });

  let left = $derived(countdown ? remaining(countdown, ticker.now) : 0);
  let frac = $derived(countdown ? left / countdown.durationMs : 0);
  const TICKS = 12;
  let lit = $derived(Math.ceil(frac * TICKS));
  let cells = $derived(Math.max(1, Math.ceil(battery.percent / 20)));
  // Idle stays compact: no AM/PM.
  let time = $derived(
    new Date(clock)
      .toLocaleTimeString([], { hour: "numeric", minute: "2-digit" })
      .replace(/\s?[AP]M$/i, "")
  );
  let lw = $state(0);
  let rw = $state(0);
  $effect(() => {
    sideWidth = Math.max(lw, rw);
  });
</script>

<div class="np">
  <div class="row" style:--side={`${Math.max(lw, rw)}px`}>
    <span class="side l">
      <span class="measure" bind:clientWidth={lw}>
        {#if mode === "rain"}
          <span class="glyph"><Icon name="rain" size={14} /></span>
        {:else if mode === "timer"}
          <svg class="arc" width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
            {#each { length: TICKS } as _, i (i)}
              <line x1="8" y1="1.2" x2="8" y2="4" transform={`rotate(${(i / TICKS) * 360} 8 8)`} class:on={i < lit} />
            {/each}
          </svg>
        {:else if mode === "charging"}
          <span class="cells" aria-hidden="true">
            {#each { length: 5 } as _, i (i)}<i class:on={i < cells} class:filling={i === cells - 1}></i>{/each}
          </span>
        {:else if mode === "media"}
          {#if m?.art}
            <img src={m.art} alt="" />
          {:else}
            <span class="glyph"><Icon name="music" size={14} /></span>
          {/if}
        {:else if mode === "weather" && w}
          <span class="glyph"><Icon name={describe(w.current.code, w.current.isDay).icon} size={14} /></span>
        {:else}
          <span class="dot"></span>
        {/if}
      </span>
    </span>
    <span class="gap" aria-hidden="true"></span>
    <span class="side r">
      <span class="measure" bind:clientWidth={rw}>
        {#if mode === "rain"}
          <span class="txt num">~{alert?.at}</span>
        {:else if mode === "timer"}
          <span class="txt num">{formatClock(left)}</span>
        {:else if mode === "charging"}
          <span class="txt num">{battery.percent}%</span>
        {:else if mode === "media"}
          <span class="eq" class:paused={!m?.playing} aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></span>
        {:else if mode === "weather" && w}
          <span class="txt num">{Math.round(w.current.temp)}°</span>
        {:else}
          <span class="txt num">{time}</span>
        {/if}
      </span>
    </span>
  </div>
</div>

<style>
  .np {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    color: var(--color-text);
  }

  .row {
    height: 32px;
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .side {
    width: var(--side);
    display: flex;
    align-items: center;
  }

  .side.l {
    justify-content: flex-end;
  }

  .side.r {
    justify-content: flex-start;
  }

  .measure {
    display: inline-flex;
    align-items: center;
    white-space: nowrap;
  }

  .gap {
    width: 26px;
    flex-shrink: 0;
  }

  .txt {
    font-size: 12px;
    font-weight: 500;
  }

  .glyph {
    display: flex;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--color-accent);
  }

  img {
    width: 20px;
    height: 20px;
    border-radius: 6px;
    object-fit: cover;
  }

  .arc line {
    stroke: var(--color-track);
    stroke-width: 1.6;
    stroke-linecap: round;
  }

  .arc line.on {
    stroke: var(--color-accent);
  }

  .cells {
    display: flex;
    gap: 1.5px;
    padding: 2px;
    border-radius: 4px;
    box-shadow: inset 0 0 0 1px var(--color-track);
  }

  .cells i {
    width: 3px;
    height: 8px;
    border-radius: 1px;
    background: var(--color-track);
  }

  /* Battery visuals carry the battery colors; the accent stays yours. */
  .cells i.on {
    background: var(--accent-charging);
  }

  .cells i.filling {
    animation: fill 1.6s ease-in-out infinite;
  }

  @keyframes fill {
    50% {
      opacity: 0.35;
    }
  }

  .eq {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 14px;
  }

  .eq i {
    width: 3px;
    height: 100%;
    border-radius: 2px;
    background: var(--color-accent);
    transform-origin: bottom;
    animation: bar 900ms ease-in-out infinite;
  }

  .eq i:nth-child(2) {
    animation-delay: -300ms;
    animation-duration: 760ms;
  }

  .eq i:nth-child(3) {
    animation-delay: -150ms;
    animation-duration: 1040ms;
  }

  .eq i:nth-child(4) {
    animation-delay: -450ms;
    animation-duration: 820ms;
  }

  .eq i:nth-child(5) {
    animation-delay: -600ms;
    animation-duration: 940ms;
  }

  .eq.paused i {
    animation: none;
    transform: scaleY(0.25);
  }

  @keyframes bar {
    0%,
    100% {
      transform: scaleY(0.3);
    }
    50% {
      transform: scaleY(1);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .eq i,
    .cells i.filling {
      animation: none;
    }
  }
</style>
