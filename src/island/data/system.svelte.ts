import { getSystemStats, type SystemStats } from "../../lib/ipc";

const HISTORY = 60; // samples (1/s) kept for sparklines

// Ref-counted 1 Hz poller. Widgets call `subscribe()` in onMount and the
// returned function on destroy; polling runs only while at least one
// subscriber exists (i.e. the panel is open on Home or System), so the
// collapsed island never wakes the Rust side for stats.
class SystemData {
  latest = $state<SystemStats | null>(null);
  cpu = $state<number[]>([]);
  mem = $state<number[]>([]);
  gpu = $state<number[]>([]);
  rx = $state<number[]>([]);
  tx = $state<number[]>([]);

  #subs = 0;
  #timer: ReturnType<typeof setInterval> | null = null;

  subscribe(): () => void {
    this.#subs++;
    if (this.#subs === 1) {
      void this.#tick();
      this.#timer = setInterval(() => void this.#tick(), 1000);
    }
    return () => {
      this.#subs--;
      if (this.#subs === 0 && this.#timer) {
        clearInterval(this.#timer);
        this.#timer = null;
      }
    };
  }

  #push(arr: number[], v: number): number[] {
    const next = arr.length >= HISTORY ? arr.slice(arr.length - HISTORY + 1) : arr.slice();
    next.push(v);
    return next;
  }

  async #tick() {
    const s = await getSystemStats().catch(() => null);
    if (!s) return;
    this.latest = s;
    this.cpu = this.#push(this.cpu, s.cpu);
    this.mem = this.#push(this.mem, s.memTotal ? (s.memUsed / s.memTotal) * 100 : 0);
    this.gpu = this.#push(this.gpu, s.gpu ?? 0);
    this.rx = this.#push(this.rx, s.netRx);
    this.tx = this.#push(this.tx, s.netTx);
  }
}

export const system = new SystemData();
