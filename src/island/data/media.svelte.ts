import { listen } from "@tauri-apps/api/event";
import { mediaGet, type MediaState } from "../../lib/ipc";

type ChangeHandler = (prev: MediaState | null, next: MediaState) => void;

// Mirror of the Rust-side now-playing state (src-tauri/src/media.rs).
class MediaData {
  state = $state<MediaState | null>(null);
  #handlers: ChangeHandler[] = [];

  constructor() {
    void mediaGet().then((s) => {
      // Initial snapshot: no change handlers, so a track that was already
      // playing when the app started doesn't pop an activity.
      if (!this.state) this.state = s;
    });
    void listen<MediaState>("media:changed", (e) => {
      const prev = this.state;
      this.state = e.payload;
      for (const h of this.#handlers) h(prev, e.payload);
    });
  }

  onChange(h: ChangeHandler) {
    this.#handlers.push(h);
  }

  get playing(): boolean {
    return !!this.state?.active && this.state.playing;
  }

  /**
   * Current position, extrapolated from the last timeline sample while
   * playing. Sources that never refresh LastUpdatedTime (it can be stale
   * or 1601-01-01) are not extrapolated, and the result is clamped to the
   * track length.
   */
  position(now: number): number {
    const s = this.state;
    if (!s || !s.active) return 0;
    const sane = s.updatedAt > 0 && s.updatedAt <= now + 1000;
    const pos = s.playing && sane ? s.positionMs + (now - s.updatedAt) : s.positionMs;
    return s.durationMs > 0 ? Math.min(Math.max(0, pos), s.durationMs) : Math.max(0, pos);
  }
}

export const media = new MediaData();
