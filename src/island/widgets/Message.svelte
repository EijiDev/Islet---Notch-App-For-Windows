<script lang="ts" module>
  import { baseTokens } from "../../lib/tokens";
  import { Persisted } from "../../lib/persisted.svelte";
  import type { BannerSpec } from "../data/banner.svelte";

  const draft = new Persisted<BannerSpec & { durationChoice: string }>("message.draft", {
    text: "",
    animation: "slide",
    speed: 1,
    color: baseTokens.color.bannerDefault,
    finish: "solid",
    durationMs: 5000,
    durationChoice: "5",
    repeat: false,
  });
</script>

<script lang="ts">
  import Icon from "../../lib/Icon.svelte";
  import { banner, type BannerAnimation } from "../data/banner.svelte";
  import type { Finish } from "../../lib/tokens";

  const animations: [BannerAnimation, string][] = [
    ["slide", "Slide"],
    ["fade", "Fade"],
    ["type", "Type-on"],
    ["scroll", "Scroll"],
    ["blur", "Blur"],
    ["pulse", "Pulse"],
  ];
  const finishes: Finish[] = ["solid", "metal", "glass", "gradient"];
  const durations = ["3", "5", "10", "custom"];

  let customSeconds = $state(20);
  let d = $derived(draft.value);

  function flash(e?: SubmitEvent) {
    e?.preventDefault();
    if (!d.text.trim()) return;
    const seconds = d.durationChoice === "custom" ? Math.max(1, customSeconds) : Number(d.durationChoice);
    d.durationMs = seconds * 1000;
    const { durationChoice: _, ...spec } = d;
    banner.show({ ...spec, text: d.text.trim() });
  }
</script>

<form class="w" onsubmit={flash}>
  <div class="compose">
    <input class="input text" placeholder="Message to flash from the notch…" bind:value={d.text} maxlength="140" />
    <button class="btn primary" type="submit" disabled={!d.text.trim()}><Icon name="message" size={13} /> Flash</button>
  </div>

  <div class="opts">
    <div class="opt">
      <span class="label">Animation</span>
      <div class="chips">
        {#each animations as [id, label] (id)}
          <button type="button" class="chip" class:on={d.animation === id} onclick={() => (d.animation = id)}>{label}</button>
        {/each}
      </div>
    </div>

    <div class="opt">
      <span class="label">Finish</span>
      <div class="chips">
        {#each finishes as f (f)}
          <button type="button" class="chip" class:on={d.finish === f} onclick={() => (d.finish = f)}>{f}</button>
        {/each}
      </div>
    </div>

    <div class="opt">
      <span class="label">Duration</span>
      <div class="chips">
        {#each durations as s (s)}
          <button type="button" class="chip" class:on={d.durationChoice === s} onclick={() => (d.durationChoice = s)}>
            {s === "custom" ? "Custom" : `${s}s`}
          </button>
        {/each}
        {#if d.durationChoice === "custom"}
          <input class="input secs" type="number" min="1" max="3600" bind:value={customSeconds} aria-label="Seconds" />
        {/if}
      </div>
    </div>

    <div class="opt row">
      <label class="speed">
        <span class="label">Speed {d.speed.toFixed(2)}×</span>
        <input type="range" min="0.25" max="3" step="0.25" bind:value={d.speed} />
      </label>
      <label class="color">
        <span class="label">Color</span>
        <input type="color" bind:value={d.color} />
      </label>
      <label class="repeat">
        <input type="checkbox" bind:checked={d.repeat} />
        <span>Repeat until dismissed</span>
      </label>
    </div>
  </div>
</form>

<style>
  .w {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .compose {
    display: flex;
    gap: 6px;
  }

  .text {
    flex: 1;
  }

  .opts {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-sm) var(--space-lg);
  }

  .opt {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .opt.row {
    flex-direction: row;
    align-items: flex-end;
    gap: var(--space-lg);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    align-items: center;
  }

  .chip {
    text-transform: capitalize;
  }

  .secs {
    width: 64px;
    height: 26px;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  input[type="range"] {
    accent-color: var(--color-accent);
    width: 140px;
  }

  input[type="color"] {
    width: 40px;
    height: 26px;
    border: none;
    border-radius: 8px;
    background: none;
    padding: 2px;
  }

  .repeat {
    flex-direction: row;
    align-items: center;
    font-size: var(--font-size-sm);
    gap: 6px;
  }

  .repeat input {
    accent-color: var(--color-accent);
  }

  button:disabled {
    opacity: 0.5;
  }
</style>
