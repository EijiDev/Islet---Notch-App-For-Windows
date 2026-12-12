import {
  usageApps,
  usageWeek,
  onUsageIcons,
  type AppsReport,
  type DayTotal,
} from "../../lib/ipc";
import { Persisted } from "../../lib/persisted.svelte";
import { IS_ISLAND } from "../../lib/windowLabel";
import { formatDuration } from "../../lib/format";
import { activities } from "./activities.svelte";

// Screen time, shared by the Home card and the Screen Time tab.
//
// Cadence: once a minute normally, every 5 s while the Screen Time tab is
// on screen (it calls watch()). Both reads are served from the tracker's
// memory (today + a per-day cache of the past days), so a tick never
// queries SQLite.

const SLOW_MS = 60_000;
const FAST_MS = 5_000;

const EMPTY: AppsReport = { apps: [], total: 0, now: null };

export const todayKey = () => {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
};

export function formatLimit(minutes: number): string {
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return h && m ? `${h}h ${m}m` : h ? `${h}h` : `${m}m`;
}

class ScreenTime {
  today = $state<AppsReport>(EMPTY);
  week = $state<DayTotal[]>([]);
  /** Bumps on every refresh; views that fetch other scopes key off it. */
  serial = $state(0);
  /** Optional daily limit in minutes (null = off). */
  limit = new Persisted<number | null>("screentime.limit", null);
  #notified = new Persisted<string>("screentime.limitNotified", "");

  #watchers = 0;
  #timer: ReturnType<typeof setInterval> | null = null;

  constructor() {
    void this.refresh();
    this.#schedule();
    // Newly extracted icons: re-read so rows pick up their image.
    void onUsageIcons(() => void this.refresh());
  }

  /** Average of the other days in the 7-day window that have data. */
  get average(): number {
    const past = this.week.slice(0, -1).filter((d) => d.seconds > 0);
    return past.length ? past.reduce((s, d) => s + d.seconds, 0) / past.length : 0;
  }

  async refresh() {
    try {
      const [today, week] = await Promise.all([usageApps("today"), usageWeek()]);
      this.today = today;
      this.week = week;
      this.serial++;
      this.#checkLimit();
    } catch {
      // Tracker unavailable (DB error): keep the last values.
    }
  }

  /** Faster updates while a view needs live numbers. */
  watch(): () => void {
    this.#watchers++;
    this.#schedule();
    void this.refresh();
    return () => {
      this.#watchers--;
      this.#schedule();
    };
  }

  #schedule() {
    if (this.#timer) clearInterval(this.#timer);
    this.#timer = setInterval(() => void this.refresh(), this.#watchers > 0 ? FAST_MS : SLOW_MS);
  }

  /** One live activity in the notch per day, when the limit is crossed. */
  #checkLimit() {
    const limit = this.limit.value;
    if (!IS_ISLAND || !limit || !this.limit.loaded || !this.#notified.loaded) return;
    const day = todayKey();
    if (this.today.total < limit * 60 || this.#notified.value === day) return;
    this.#notified.value = day;
    activities.push({
      kind: "notification",
      app: "Screen Time",
      title: "Daily limit reached",
      body: `${formatDuration(this.today.total)} today · limit ${formatLimit(limit)}`,
      icon: null,
    });
  }
}

export const screenTime = new ScreenTime();
