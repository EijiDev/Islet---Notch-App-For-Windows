<script lang="ts">
  // Odometer roll for big numbers: each digit is a 0–9 strip moved with
  // translateY, so a change rolls on the compositor (transform only).
  // Characters are keyed by their position from the right, so 9 → 10
  // keeps the units digit's strip and just adds a tens strip.
  let { value }: { value: string | number } = $props();

  let chars = $derived(String(value).split(""));
  const DIGITS = "0123456789".split("");
</script>

<span class="odo num" aria-label={String(value)}>
  {#each chars as ch, i (chars.length - i)}
    {#if ch >= "0" && ch <= "9"}
      <span class="slot" aria-hidden="true">
        <span class="strip" style:transform={`translateY(${-Number(ch) * 10}%)`}>
          {#each DIGITS as d (d)}<span>{d}</span>{/each}
        </span>
      </span>
    {:else}
      <span class="sep" aria-hidden="true">{ch}</span>
    {/if}
  {/each}
</span>

<style>
  .odo {
    display: inline-flex;
    line-height: 1;
    overflow: hidden;
    vertical-align: bottom;
  }

  .sep {
    white-space: pre;
  }

  .slot {
    display: inline-block;
    height: 1em;
    overflow: hidden;
  }

  .strip {
    display: flex;
    flex-direction: column;
    transition: transform var(--odometer-ms) cubic-bezier(0.2, 0.9, 0.25, 1.15);
    will-change: transform;
  }

  .strip span {
    height: 1em;
  }

  @media (prefers-reduced-motion: reduce) {
    .strip {
      transition: none;
    }
  }
</style>
