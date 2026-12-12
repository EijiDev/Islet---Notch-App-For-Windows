<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../lib/Icon.svelte";
  import { media } from "../data/media.svelte";
  import { ticker } from "../data/focus.svelte";
  import { mediaControl } from "../../lib/ipc";
  import { formatClock } from "../../lib/format";
  import { nav } from "../nav.svelte";

  onMount(() => ticker.subscribe());

  let s = $derived(media.state);
  let pos = $derived(media.position(ticker.now));
  let progress = $derived(s && s.durationMs > 0 ? pos / s.durationMs : 0);

  function ctl(e: MouseEvent, action: "toggle" | "next" | "prev") {
    e.stopPropagation();
    void mediaControl(action);
  }
</script>

{#if s && s.active}
  <div class="media">
    {#if s.art}
      <img class="art" src={s.art} alt="" />
    {:else}
      <span class="art placeholder"><Icon name="music" size={22} /></span>
    {/if}

    <div class="info">
      <span class="title">{s.title || "Unknown title"}</span>
      <span class="sub muted">{s.artist || s.app}</span>
      {#if s.durationMs > 0}
        <div class="timeline">
          <span class="num t">{formatClock(pos)}</span>
          <div class="track"><div class="fill" style:transform={`scaleX(${progress})`}></div></div>
          <span class="num t">{formatClock(s.durationMs)}</span>
        </div>
      {/if}
    </div>

    <div class="controls">
      <!-- No stopPropagation: the host's click then opens the panel on this tab. -->
      <button class="ctl" onclick={() => nav.go("lyrics")} aria-label="Lyrics">
        <Icon name="lyrics" size={16} />
      </button>
      <button class="ctl" onclick={(e) => ctl(e, "prev")} disabled={!s.canPrev} aria-label="Previous">
        <Icon name="prev" size={16} />
      </button>
      <button class="ctl main" onclick={(e) => ctl(e, "toggle")} aria-label={s.playing ? "Pause" : "Play"}>
        <Icon name={s.playing ? "pause" : "play"} size={16} />
      </button>
      <button class="ctl" onclick={(e) => ctl(e, "next")} disabled={!s.canNext} aria-label="Next">
        <Icon name="next" size={16} />
      </button>
    </div>
  </div>
{/if}

<style>
  .media {
    height: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 16px 0 12px;
  }

  .art {
    width: 60px;
    height: 60px;
    border-radius: 14px;
    object-fit: cover;
    flex-shrink: 0;
  }

  .placeholder {
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color-well);
    color: var(--color-text-muted);
  }

  .info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .title {
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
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
    margin-top: 4px;
  }

  .t {
    font-size: 10px;
    color: var(--color-text-muted);
  }

  .track {
    flex: 1;
    height: 4px;
    border-radius: 2px;
    background: var(--color-track);
    overflow: hidden;
  }

  .fill {
    height: 100%;
    background: var(--color-accent);
    transform-origin: left;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .ctl {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--color-text);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }

  .ctl:hover {
    background: var(--color-hover);
  }

  .ctl.main {
    width: 38px;
    height: 38px;
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .ctl:disabled {
    opacity: 0.3;
    cursor: default;
  }
</style>
