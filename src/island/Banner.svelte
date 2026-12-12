<script lang="ts">
  import { onMount } from "svelte";
  import type { BannerSpec } from "./data/banner.svelte";

  let { spec, onDismiss }: { spec: BannerSpec; onDismiss: () => void } = $props();

  // Base cycle lengths at 1× speed. One cycle = one full in/hold/out pass;
  // cycles repeat for the banner's duration (or forever with `repeat`).
  const BASE_MS: Record<BannerSpec["animation"], number> = {
    slide: 2400,
    fade: 2400,
    type: 0, // driven by JS below
    scroll: 0, // depends on text length
    blur: 2400,
    pulse: 1200,
  };

  let cycleMs = $derived(
    spec.animation === "scroll"
      ? (3000 + spec.text.length * 110) / spec.speed
      : BASE_MS[spec.animation] / spec.speed
  );

  // Type-on reveals characters with a timer instead of animating
  // clip-path/width, which would force layout or paint on every frame.
  let typed = $state(0);

  onMount(() => {
    const timers: ReturnType<typeof setTimeout>[] = [];

    if (spec.animation === "type") {
      const perChar = 55 / spec.speed;
      const hold = 1200 / spec.speed;
      const run = () => {
        typed = 0;
        const iv = setInterval(() => {
          typed++;
          if (typed >= spec.text.length) {
            clearInterval(iv);
            timers.push(setTimeout(run, hold));
          }
        }, perChar);
        timers.push(iv as unknown as ReturnType<typeof setTimeout>);
      };
      run();
    }

    if (!spec.repeat) timers.push(setTimeout(onDismiss, spec.durationMs));

    return () => timers.forEach((t) => {
      clearTimeout(t);
      clearInterval(t);
    });
  });
</script>

<!-- The notch shape draws the surface (with the banner's finish); this
     is content only. -->
<button
  class="banner"
  style:--cycle={`${cycleMs}ms`}
  style:--tint={spec.color}
  onclick={onDismiss}
  title="Click to dismiss"
>
  <span class="dot"></span>
  <span class="track">
    {#if spec.animation === "scroll"}
      <span class="marquee"><span class="text">{spec.text}</span></span>
    {:else if spec.animation === "type"}
      <span class="text">{spec.text.slice(0, typed)}<span class="caret">▍</span></span>
    {:else}
      <span class="text anim-{spec.animation}">{spec.text}</span>
    {/if}
  </span>
</button>

<style>
  .banner {
    width: 460px;
    height: 44px;
    border: none;
    background: transparent;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 22px;
    color: var(--tint);
    font: inherit;
    cursor: pointer;
    animation: appear 260ms ease-out 80ms backwards;
  }

  @keyframes appear {
    from {
      opacity: 0;
    }
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--tint);
    flex-shrink: 0;
    animation: glow var(--cycle) ease-in-out infinite;
  }

  @keyframes glow {
    50% {
      opacity: 0.35;
    }
  }

  .track {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-align: center;
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
  }

  .text {
    display: inline-block;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    vertical-align: middle;
    will-change: transform, opacity;
  }

  .anim-slide {
    animation: slide var(--cycle) cubic-bezier(0.22, 1, 0.36, 1) infinite;
  }

  @keyframes slide {
    0% {
      transform: translateY(-140%);
      opacity: 0;
    }
    18%,
    82% {
      transform: none;
      opacity: 1;
    }
    100% {
      transform: translateY(140%);
      opacity: 0;
    }
  }

  .anim-fade {
    animation: fade var(--cycle) ease-in-out infinite;
  }

  @keyframes fade {
    0%,
    100% {
      opacity: 0;
    }
    20%,
    80% {
      opacity: 1;
    }
  }

  .anim-blur {
    will-change: filter, opacity;
    animation: blur var(--cycle) ease-in-out infinite;
  }

  @keyframes blur {
    0%,
    100% {
      filter: blur(10px);
      opacity: 0;
    }
    25%,
    75% {
      filter: blur(0);
      opacity: 1;
    }
  }

  .anim-pulse {
    animation: pulse var(--cycle) ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      transform: scale(1.07);
    }
  }

  /* Marquee: the wrapper's left padding equals the track width, so
     translating it by -100% of its own width scrolls the text fully in
     from the right and out on the left. */
  .marquee {
    display: inline-block;
    padding-left: 100%;
    animation: marquee var(--cycle) linear infinite;
    will-change: transform;
  }

  .marquee .text {
    max-width: none;
    overflow: visible;
  }

  @keyframes marquee {
    to {
      transform: translateX(-100%);
    }
  }

  .caret {
    animation: glow 900ms steps(1) infinite;
  }

  @media (prefers-reduced-motion: reduce) {
    .text,
    .marquee,
    .dot,
    .banner {
      animation: none !important;
    }
  }
</style>
