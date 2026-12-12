import { listen } from "@tauri-apps/api/event";
import { storeGet, storeSet } from "./ipc";

// Reactive value backed by a key in the Rust JSON store.
//
// Widgets mutate `.value` freely (deep reactivity via $state); every
// change is written back after a short debounce so typing in Notes
// doesn't hit the disk on every keystroke. Instances are module-level
// singletons, so state survives the panel collapsing (which unmounts the
// widget components) and is loaded from disk exactly once per window.
//
// Cross-window: the Rust side broadcasts `store:changed` after every
// write; other windows holding the same key re-read it. Both directions
// compare serialized JSON first, so an echo of our own write (or a reload
// that changes nothing) never triggers another write — no ping-pong.
export class Persisted<T> {
  value = $state() as T;
  loaded = $state(false);

  #key: string;
  #timer: ReturnType<typeof setTimeout> | null = null;
  #lastSaved = "";

  constructor(key: string, fallback: T, delayMs = 400) {
    this.#key = key;
    this.value = fallback;

    void storeGet<T>(key).then((stored) => {
      if (stored !== null && stored !== undefined) this.value = stored;
      this.#lastSaved = JSON.stringify(this.value);
      this.loaded = true;

      $effect.root(() => {
        $effect(() => {
          // Deep-read so nested mutations are tracked too.
          const snapshot = JSON.stringify(this.value);
          if (snapshot === this.#lastSaved) return;
          if (this.#timer) clearTimeout(this.#timer);
          this.#timer = setTimeout(() => {
            this.#lastSaved = snapshot;
            void storeSet(this.#key, JSON.parse(snapshot));
          }, delayMs);
        });
      });
    });

    void listen<{ key: string }>("store:changed", (e) => {
      if (e.payload.key === this.#key) void this.reload();
    });
  }

  /** Re-read from disk, e.g. after another window or Rust updated the key. */
  async reload(): Promise<void> {
    const stored = await storeGet<T>(this.#key);
    if (stored === null || stored === undefined) return;
    const raw = JSON.stringify(stored);
    if (raw === JSON.stringify(this.value)) return;
    this.#lastSaved = raw;
    this.value = stored;
  }
}
