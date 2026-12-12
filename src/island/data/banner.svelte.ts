import type { Finish } from "../../lib/tokens";

export type BannerAnimation = "slide" | "fade" | "type" | "scroll" | "blur" | "pulse";

export interface BannerSpec {
  text: string;
  animation: BannerAnimation;
  /** Animation speed multiplier, 0.25 (slow) – 3 (fast). */
  speed: number;
  color: string;
  finish: Finish;
  durationMs: number;
  /** Keep looping until the user clicks the banner. */
  repeat: boolean;
}

// The banner is rendered by Island.svelte (it replaces the pill and
// resizes the window); widgets only ever call show(). Single-slot by
// design: a new banner replaces the current one instead of queueing,
// since a stale queued message is worse than a skipped one.
class BannerState {
  current = $state<BannerSpec | null>(null);
  /** Bumped per show() so the same spec shown twice still restarts. */
  serial = $state(0);

  show(spec: BannerSpec) {
    this.current = spec;
    this.serial++;
  }

  dismiss() {
    this.current = null;
  }
}

export const banner = new BannerState();
