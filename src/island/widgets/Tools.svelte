<script lang="ts" module>
  import { Persisted } from "../../lib/persisted.svelte";

  export const pickedColors = new Persisted<string[]>("tools.colors", []);
</script>

<script lang="ts">
  import Icon from "../../lib/Icon.svelte";
  import { openRuler, pickScreenColor } from "../../lib/ipc";

  // EyeDropper (Chromium/WebView2) samples anywhere on screen with a
  // native magnifier. The Rust GetPixel path is the fallback for WebView2
  // runtimes without it: it samples whatever is under the cursor after a
  // short countdown, which is cruder but works everywhere.
  const hasEyeDropper = "EyeDropper" in window;

  let countdown = $state(0);
  let copied = $state<string | null>(null);
  let current = $derived(pickedColors.value[0] ?? null);

  function remember(hex: string) {
    const v = hex.toLowerCase();
    pickedColors.value = [v, ...pickedColors.value.filter((c) => c !== v)].slice(0, 14);
  }

  async function pick() {
    if (hasEyeDropper) {
      try {
        const result = await new (window as any).EyeDropper().open();
        remember(result.sRGBHex);
      } catch {
        /* user pressed Esc */
      }
      return;
    }
    countdown = 3;
    const t = setInterval(async () => {
      countdown--;
      if (countdown === 0) {
        clearInterval(t);
        remember(await pickScreenColor());
      }
    }, 1000);
  }

  function rgb(hex: string) {
    const n = parseInt(hex.slice(1), 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }

  function hsl(hex: string) {
    const [r, g, b] = rgb(hex).map((v) => v / 255);
    const max = Math.max(r, g, b);
    const min = Math.min(r, g, b);
    const l = (max + min) / 2;
    let h = 0;
    let s = 0;
    if (max !== min) {
      const d = max - min;
      s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
      h = max === r ? (g - b) / d + (g < b ? 6 : 0) : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
      h *= 60;
    }
    return `hsl(${Math.round(h)} ${Math.round(s * 100)}% ${Math.round(l * 100)}%)`;
  }

  async function copy(text: string) {
    await navigator.clipboard.writeText(text);
    copied = text;
    setTimeout(() => (copied = copied === text ? null : copied), 1200);
  }
</script>

<div class="grid">
  <section class="card picker">
    <div class="head">
      <span class="label">Color picker</span>
      <button class="btn small primary" onclick={pick} disabled={countdown > 0}>
        <Icon name="pipette" size={13} />
        {countdown > 0 ? `Hover a pixel… ${countdown}` : "Pick color"}
      </button>
    </div>

    {#if current}
      <div class="current">
        <div class="swatch" style:background={current}></div>
        <div class="formats">
          {#each [current.toUpperCase(), `rgb(${rgb(current).join(", ")})`, hsl(current)] as f (f)}
            <button class="fmt num" onclick={() => copy(f)} title="Copy">
              {copied === f ? "Copied" : f}
            </button>
          {/each}
        </div>
      </div>
      <div class="history">
        {#each pickedColors.value as c (c)}
          <button class="dot" style:background={c} title={c} aria-label={c} onclick={() => remember(c)}></button>
        {/each}
      </div>
    {:else}
      <div class="empty">
        {hasEyeDropper ? "Pick any pixel on screen" : "Click Pick color, then hover the pixel"} <span class="kbd">Esc</span> cancels
      </div>
    {/if}
  </section>

  <section class="card ruler">
    <span class="label">Screen ruler</span>
    <span class="muted"><Icon name="ruler" size={34} stroke={1.4} /></span>
    <p class="muted">Drag across the screen to measure in physical pixels. Hold Shift to lock to a line. Press Esc to close.</p>
    <button class="btn" onclick={() => openRuler()}>Open ruler</button>
  </section>
</div>

<style>
  .grid {
    height: 100%;
    display: grid;
    grid-template-columns: 1.6fr 1fr;
    gap: var(--space-grid);
  }

  .picker {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .current {
    display: flex;
    gap: var(--space-md);
    align-items: center;
  }

  .swatch {
    width: 84px;
    height: 84px;
    border-radius: var(--radius-card);
    box-shadow: inset 0 0 0 1px var(--color-highlight);
    flex-shrink: 0;
  }

  .formats {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .fmt {
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    font-size: var(--font-size-sm);
    text-align: left;
    padding: 3px 8px;
    border-radius: 8px;
    cursor: pointer;
  }

  .fmt:hover {
    background: var(--color-well);
  }

  .history {
    margin-top: auto;
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }

  .dot {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: none;
    box-shadow: inset 0 0 0 1px var(--color-highlight);
    cursor: pointer;
    padding: 0;
  }

  .ruler {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-sm);
  }

  p {
    margin: 0;
    font-size: var(--font-size-xs);
    line-height: 1.45;
  }

  .ruler .btn {
    margin-top: auto;
  }

  button:disabled {
    opacity: 0.6;
  }
</style>
