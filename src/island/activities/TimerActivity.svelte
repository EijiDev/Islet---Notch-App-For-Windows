<script lang="ts">
  import Icon from "../../lib/Icon.svelte";
  import { focus, start, pomodoroDone, pomodoroLabel } from "../data/focus.svelte";

  let {
    label,
    pomodoro,
    onDone,
  }: { label: string; pomodoro: boolean; onDone: () => void } = $props();

  // After a pomodoro phase ends, focus.svelte.ts has already switched to
  // the next phase; offer to start it in one click.
  let nextPhase = $derived(focus.value.pomodoro.phase);

  function startNext(e: MouseEvent) {
    e.stopPropagation();
    start(focus.value.pomodoro.timer, pomodoroDone);
    onDone();
  }
</script>

<div class="row">
  <span class="icon"><Icon name="timer" size={20} /></span>
  <div class="text">
    <span class="title">{label} done</span>
    <span class="muted sub">Time's up</span>
  </div>
  {#if pomodoro}
    <button class="btn small primary" onclick={startNext}>
      <Icon name="play" size={11} /> {pomodoroLabel(nextPhase)}
    </button>
  {/if}
</div>

<style>
  .row {
    height: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 14px 0 16px;
  }

  .icon {
    display: flex;
    color: var(--color-text);
    animation: ring 1.2s ease-in-out 3;
    transform-origin: 50% 20%;
  }

  @keyframes ring {
    0%,
    50%,
    100% {
      transform: rotate(0);
    }
    10%,
    30% {
      transform: rotate(-14deg);
    }
    20%,
    40% {
      transform: rotate(14deg);
    }
  }

  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .title {
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
  }

  .sub {
    font-size: var(--font-size-xs);
  }

  @media (prefers-reduced-motion: reduce) {
    .icon {
      animation: none;
    }
  }
</style>
