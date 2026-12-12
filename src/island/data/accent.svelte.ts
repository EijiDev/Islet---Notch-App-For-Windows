import { focus } from "./focus.svelte";
import { media } from "./media.svelte";
import { activityConfig } from "../../lib/activityConfig.svelte";

// The living accent ("ember"): the accent says what the island is doing.
//
// Priority: focus running > media playing > idle (the user's accent).
// Battery state is NOT an accent state: it would hide the user's chosen
// color whenever the laptop is charging or low. Battery visuals (notch
// cells, header glyph, charging activity) use --accent-charging /
// --accent-low directly instead.
// The state tokens are referenced as var(--accent-*) so Settings changes
// (which rewrite --accent-idle) apply without this module re-running;
// --color-accent is a registered <color> property with a 400ms
// transition (theme.css), so every switch crossfades.

export type AccentState = "idle" | "focus" | "media";

/** Picks a legible accent from album art: a saturated, mid-light color. */
async function sampleArt(dataUrl: string): Promise<string | null> {
  const img = new Image();
  img.src = dataUrl;
  await img.decode();
  const size = 24;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) return null;
  ctx.drawImage(img, 0, 0, size, size);
  const px = ctx.getImageData(0, 0, size, size).data;

  let r = 0, g = 0, b = 0, total = 0;
  for (let i = 0; i < px.length; i += 4) {
    const R = px[i] / 255, G = px[i + 1] / 255, B = px[i + 2] / 255;
    const max = Math.max(R, G, B), min = Math.min(R, G, B);
    const sat = max === 0 ? 0 : (max - min) / max;
    // Favor vivid pixels; ignore near-black and near-white.
    if (max < 0.18 || (min > 0.88 && sat < 0.1)) continue;
    const w = sat * sat * max;
    r += R * w; g += G * w; b += B * w; total += w;
  }
  if (total < 1.5) return null; // greyscale art: keep the idle accent

  r /= total; g /= total; b /= total;
  // To HSL, then clamp into a band that reads on #0b0b0b.
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  let h = 0;
  const l0 = (max + min) / 2;
  const d = max - min;
  const s0 = d === 0 ? 0 : d / (1 - Math.abs(2 * l0 - 1));
  if (d !== 0) {
    h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    h *= 60;
    if (h < 0) h += 360;
  }
  const s = Math.max(0.55, Math.min(0.9, s0));
  const l = Math.max(0.56, Math.min(0.68, l0));
  return `hsl(${Math.round(h)} ${Math.round(s * 100)}% ${Math.round(l * 100)}%)`;
}

class AccentEngine {
  mediaColor = $state<string | null>(null);
  #artKey = "";

  get focusRunning(): boolean {
    const f = focus.value;
    return (
      f.pomodoro.timer.endsAt !== null ||
      f.stopwatch.startedAt !== null ||
      f.timers.some((t) => t.endsAt !== null)
    );
  }

  get state(): AccentState {
    if (this.focusRunning) return "focus";
    if (activityConfig.value.media && media.playing && this.mediaColor) return "media";
    return "idle";
  }

  get css(): string {
    switch (this.state) {
      case "focus":
        return "var(--accent-focus)";
      case "media":
        return this.mediaColor!;
      default:
        return "var(--accent-idle)";
    }
  }

  async updateArt(art: string | null) {
    if (!art) {
      this.#artKey = "";
      this.mediaColor = null;
      return;
    }
    if (art === this.#artKey) return;
    this.#artKey = art;
    const color = await sampleArt(art).catch(() => null);
    if (this.#artKey === art) this.mediaColor = color;
  }
}

export const accent = new AccentEngine();

$effect.root(() => {
  // Tell applyTokens() not to overwrite --color-accent in this window.
  document.documentElement.dataset.accentEngine = "on";

  $effect(() => {
    document.documentElement.style.setProperty("--color-accent", accent.css);
    document.documentElement.dataset.accentState = accent.state;
  });

  $effect(() => {
    void accent.updateArt(media.state?.active ? media.state.art : null);
  });
});
