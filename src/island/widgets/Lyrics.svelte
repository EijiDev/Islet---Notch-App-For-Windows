<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../lib/Icon.svelte";
  import { media } from "../data/media.svelte";
  import { lyrics } from "../data/lyrics.svelte";
  import { ticker } from "../data/focus.svelte";
  import { mediaControl, type MediaAction } from "../../lib/ipc";
  import { formatClock } from "../../lib/format";

  // Player on the left, lyrics on the right. Synced lyrics scroll so the
  // line being sung sits in the middle; the column moves with a transform
  // only (no layout per frame).
  onMount(() => {
    const stopTick = ticker.subscribe();
    const release = lyrics.want();
    return () => {
      stopTick();
      release();
    };
  });

  let s = $derived(media.state);
  let active = $derived(!!s && s.active && !!s.title);
  let now = $derived(media.position(ticker.now));
  let progress = $derived(s && s.durationMs > 0 ? now / s.durationMs : 0);
  // A little lead so the highlight lands as the line starts, not after.
  let idx = $derived(lyrics.status === "synced" ? lyrics.indexAt(now + 250) : -1);

  let viewport: HTMLDivElement | undefined = $state();
  let rows: HTMLElement[] = $state([]);
  let shift = $state(0);

  $effect(() => {
    const el = rows[Math.max(idx, 0)];
    if (!viewport || !el || lyrics.status !== "synced") return;
    shift = el.offsetTop + el.offsetHeight / 2 - viewport.clientHeight / 2;
  });

  function ctl(action: MediaAction) {
    void mediaControl(action);
  }

  function seekTo(e: MouseEvent) {
    if (!s || !s.canSeek || s.durationMs <= 0) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const f = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
    ctl(`seek:${Math.round(f * s.durationMs)}`);
  }

  // Tapping a synced line jumps the song to it.
  function seekLine(i: number) {
    if (!s?.canSeek) return;
    ctl(`seek:${Math.max(0, lyrics.lines[i].t)}`);
  }
</script>

<div class="w">
  {#if !active}
    <div class="empty">
      <span class="tile"><Icon name="lyrics" size={20} /></span>
      <p class="t">Play a song to see its lyrics</p>
      <p class="muted">Works with Spotify and any app that shows in Windows media controls.</p>
    </div>
  {:else}
    <section class="player">
      <div class="now">
        {#if s!.art}<img class="art" src={s!.art} alt="" />{:else}<span class="art ph"><Icon name="music" size={20} /></span>{/if}
        <div class="meta">
          <span class="title">{s!.title}</span>
          <span class="muted sub">{s!.artist || s!.app}</span>
        </div>
      </div>

      {#if s!.durationMs > 0}
        <div class="timeline">
          <span class="num tm">{formatClock(now)}</span>
          <button class="track" class:seekable={s!.canSeek} onclick={seekTo} disabled={!s!.canSeek} aria-label="Seek">
            <span class="bar"><span class="fill" style:transform={`scaleX(${progress})`}></span></span>
          </button>
          <span class="num tm">{formatClock(s!.durationMs)}</span>
        </div>
      {/if}

      <div class="controls">
        <button class="ctl side" class:on={s!.shuffle} onclick={() => ctl("shuffle")} disabled={!s!.canShuffle} aria-label="Shuffle" aria-pressed={s!.shuffle}>
          <Icon name="shuffle" size={16} />
        </button>
        <button class="ctl" onclick={() => ctl("prev")} disabled={!s!.canPrev} aria-label="Previous">
          <Icon name="prev" size={18} />
        </button>
        <button class="ctl main" onclick={() => ctl("toggle")} aria-label={s!.playing ? "Pause" : "Play"}>
          <Icon name={s!.playing ? "pause" : "play"} size={18} />
        </button>
        <button class="ctl" onclick={() => ctl("next")} disabled={!s!.canNext} aria-label="Next">
          <Icon name="next" size={18} />
        </button>
        <button
          class="ctl side"
          class:on={s!.repeat !== "none"}
          onclick={() => ctl("repeat")}
          disabled={!s!.canRepeat}
          aria-label={s!.repeat === "track" ? "Repeat one" : "Repeat"}
          aria-pressed={s!.repeat !== "none"}
        >
          <Icon name="repeat" size={16} />
          {#if s!.repeat === "track"}<span class="one">1</span>{/if}
        </button>
      </div>
    </section>

    <section class="lyr">
      {#if lyrics.status === "synced"}
        <div class="viewport synced" bind:this={viewport}>
          <div class="col" style:transform={`translateY(${-shift}px)`}>
            {#each lyrics.lines as line, i (i)}
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
              <p bind:this={rows[i]} class="line" class:on={i === idx} class:past={i < idx} class:seekable={s!.canSeek} onclick={() => seekLine(i)}>
                {line.text || "♪"}
              </p>
            {/each}
          </div>
        </div>
      {:else if lyrics.status === "plain"}
        <div class="viewport plain">
          {#each lyrics.lines as line, i (i)}
            <p class="pline">{line.text || " "}</p>
          {/each}
        </div>
      {:else}
        <div class="empty small">
          {#if lyrics.status === "loading" || lyrics.status === "idle"}
            <p class="muted">Finding lyrics…</p>
          {:else if lyrics.status === "instrumental"}
            <p class="t">Instrumental</p>
            <p class="muted">No words in this one.</p>
          {:else if lyrics.status === "none"}
            <p class="t">No lyrics found</p>
            <button class="btn" onclick={() => lyrics.retry()}>Try again</button>
          {:else}
            <p class="t">Couldn't reach the lyrics service</p>
            <button class="btn" onclick={() => lyrics.retry()}>Try again</button>
          {/if}
        </div>
      {/if}
      <span class="credit muted">Lyrics from LRCLIB</span>
    </section>
  {/if}
</div>

<style>
  .w {
    height: 100%;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.25fr);
    gap: var(--space-lg);
    min-height: 0;
  }

  /* ---- player ---- */

  .player {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: var(--space-md);
    min-width: 0;
    padding-left: var(--space-xs);
  }

  .now {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    min-width: 0;
  }

  .art {
    width: 64px;
    height: 64px;
    border-radius: 14px;
    object-fit: cover;
    flex-shrink: 0;
    box-shadow: 0 6px 18px rgb(0 0 0 / 0.35);
  }

  .ph {
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color-well);
    color: var(--color-text-muted);
  }

  .meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .title {
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-bold);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sub {
    font-size: var(--font-size-xs);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .timeline {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .tm {
    font-size: 10px;
    color: var(--color-text-muted);
    min-width: 28px;
  }

  .tm:last-child {
    text-align: right;
  }

  /* Tall hit area, thin bar. */
  .track {
    flex: 1;
    padding: 6px 0;
    border: none;
    background: transparent;
    display: flex;
    cursor: default;
  }

  .track.seekable {
    cursor: pointer;
  }

  .bar {
    flex: 1;
    height: 4px;
    border-radius: 2px;
    background: var(--color-track);
    overflow: hidden;
  }

  .fill {
    display: block;
    height: 100%;
    background: var(--color-text);
    transform-origin: left;
  }

  .track.seekable:hover .fill {
    background: var(--color-accent);
  }

  .controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 2px;
  }

  .ctl {
    position: relative;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--color-text);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }

  .ctl:hover:not(:disabled) {
    background: var(--color-hover);
  }

  .ctl.side {
    color: var(--color-text-muted);
  }

  .ctl.side.on {
    color: var(--color-accent);
  }

  .ctl.side.on::after {
    content: "";
    position: absolute;
    bottom: 3px;
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: currentColor;
  }

  .one {
    position: absolute;
    top: 5px;
    right: 5px;
    font-size: 8px;
    font-weight: var(--font-weight-bold);
    line-height: 1;
  }

  .ctl.main {
    width: 42px;
    height: 42px;
    background: var(--color-text);
    color: var(--color-bg);
  }

  .ctl.main:hover {
    background: var(--color-text);
    transform: scale(1.05);
  }

  .ctl:disabled {
    opacity: 0.3;
    cursor: default;
  }

  /* ---- lyrics ---- */

  .lyr {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  .viewport {
    flex: 1;
    min-height: 0;
  }

  .synced {
    overflow: hidden;
    position: relative;
    mask-image: linear-gradient(transparent, #000 25%, #000 75%, transparent);
  }

  .col {
    transition: transform 0.45s cubic-bezier(0.2, 0.8, 0.2, 1);
    will-change: transform;
  }

  .line {
    margin: 0;
    padding: 4px 0;
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
    line-height: 1.3;
    color: var(--color-text-muted);
    opacity: 0.6;
    transform-origin: left center;
    transition: opacity 0.3s, color 0.3s, transform 0.3s, font-weight 0.3s;
  }

  .line.seekable {
    cursor: pointer;
  }

  .line.seekable:hover {
    opacity: 0.9;
  }

  .line.past {
    opacity: 0.35;
  }

  .line.on {
    color: var(--color-text);
    font-weight: var(--font-weight-bold);
    opacity: 1;
    transform: scale(1.06);
  }

  .plain {
    overflow-y: auto;
    padding-right: var(--space-sm);
    scrollbar-width: thin;
    scrollbar-color: var(--color-track) transparent;
  }

  .pline {
    margin: 0;
    line-height: 1.6;
    min-height: 1.6em;
  }

  /* ---- states ---- */

  .empty {
    grid-column: 1 / -1;
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    text-align: center;
  }

  .empty p {
    margin: 0;
  }

  .tile {
    width: 44px;
    height: 44px;
    border-radius: 14px;
    background: var(--color-icon-tile);
    color: var(--color-text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 4px;
  }

  .t {
    font-weight: var(--font-weight-medium);
  }

  .credit {
    position: absolute;
    right: 0;
    bottom: 0;
    font-size: 10px;
    opacity: 0.6;
  }

  @media (prefers-reduced-motion: reduce) {
    .col,
    .line {
      transition: none;
    }
  }
</style>
