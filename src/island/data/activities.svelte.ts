import { listen } from "@tauri-apps/api/event";
import { activityConfig } from "../../lib/activityConfig.svelte";
import { setVolumeOsd } from "../../lib/ipc";
import { media } from "./media.svelte";
import { IS_ISLAND } from "../../lib/windowLabel";
import { findUpdate } from "../../lib/updater";

// Live activities: short-lived expansions of the pill.
//
// Scheduling model: one visible slot plus a small priority queue.
// * OSD (volume/brightness) is user-initiated and must feel instant: it
//   preempts anything and updates in place while keys are held.
// * Anything else with higher priority preempts the current activity,
//   which goes back to the front of the queue and resumes afterwards.
// * Lower/equal priority waits its turn. Media is coalesced: only the
//   latest track change is kept, since a stale "now playing" is useless.
// * Hovering an activity pauses its timeout so it doesn't vanish while
//   you're reaching for a button.

export type Activity =
  | { kind: "media" }
  | { kind: "charging"; acOnline: boolean; percent: number | null }
  | { kind: "osd"; target: "volume" | "brightness"; level: number; muted: boolean }
  | { kind: "notification"; app: string; title: string; body: string; icon: string | null }
  | { kind: "timer"; label: string; pomodoro: boolean };

interface Entry {
  id: number;
  activity: Activity;
  priority: number;
  durationMs: number;
}

const PRIORITY: Record<Activity["kind"], number> = {
  media: 1,
  charging: 2,
  notification: 3,
  timer: 4,
  osd: 5,
};

const DURATION: Record<Activity["kind"], number> = {
  media: 4000,
  charging: 3500,
  notification: 6000,
  timer: 10000,
  osd: 1600,
};

/** Window footprint per activity kind (logical px). */
export const ACTIVITY_SIZE: Record<Activity["kind"], { width: number; height: number }> = {
  media: { width: 440, height: 88 },
  charging: { width: 300, height: 52 },
  osd: { width: 300, height: 44 },
  notification: { width: 460, height: 84 },
  timer: { width: 400, height: 60 },
};

const MAX_QUEUE = 6;

class Activities {
  current = $state<Entry | null>(null);
  #queue: Entry[] = [];
  #timer: ReturnType<typeof setTimeout> | null = null;
  #hovered = false;
  #nextId = 1;

  push(activity: Activity) {
    const entry: Entry = {
      id: this.#nextId++,
      activity,
      priority: PRIORITY[activity.kind],
      durationMs: DURATION[activity.kind],
    };
    const cur = this.current;

    // Same OSD already showing: update in place and extend.
    if (
      cur &&
      activity.kind === "osd" &&
      cur.activity.kind === "osd" &&
      cur.activity.target === activity.target
    ) {
      cur.activity = activity;
      this.#arm(entry.durationMs);
      return;
    }

    if (!cur) {
      this.#show(entry);
      return;
    }

    if (entry.priority > cur.priority) {
      // Preempted entries resume later (except an OSD, which is stale by then).
      if (cur.activity.kind !== "osd") this.#enqueue(cur, true);
      this.#show(entry);
      return;
    }

    this.#enqueue(entry, false);
  }

  dismiss() {
    this.#clearTimer();
    const next = this.#queue.shift() ?? null;
    if (next) this.#show(next);
    else this.current = null;
  }

  hover(on: boolean) {
    this.#hovered = on;
    if (!this.current) return;
    if (on) this.#clearTimer();
    else this.#arm(1500);
  }

  #enqueue(entry: Entry, front: boolean) {
    if (entry.activity.kind === "media") {
      this.#queue = this.#queue.filter((e) => e.activity.kind !== "media");
    }
    if (front) this.#queue.unshift(entry);
    else {
      const i = this.#queue.findIndex((e) => e.priority < entry.priority);
      if (i === -1) this.#queue.push(entry);
      else this.#queue.splice(i, 0, entry);
    }
    this.#queue = this.#queue.slice(0, MAX_QUEUE);
  }

  #show(entry: Entry) {
    this.current = entry;
    if (!this.#hovered) this.#arm(entry.durationMs);
  }

  #arm(ms: number) {
    this.#clearTimer();
    this.#timer = setTimeout(() => this.dismiss(), ms);
  }

  #clearTimer() {
    if (this.#timer) clearTimeout(this.#timer);
    this.#timer = null;
  }
}

export const activities = new Activities();

// --- sources -----------------------------------------------------------------

const cfg = () => activityConfig.value;

void listen<{ acOnline: boolean; percent: number | null }>("power:changed", (e) => {
  if (cfg().charging) activities.push({ kind: "charging", ...e.payload });
});

void listen<{ level: number; muted: boolean }>("osd:volume", (e) => {
  // The hook only exists while volumeOsd is on, so no config check here:
  // if a key was swallowed, the user must see the result.
  activities.push({ kind: "osd", target: "volume", level: e.payload.level, muted: e.payload.muted });
});

void listen<{ level: number }>("osd:brightness", (e) => {
  if (cfg().brightnessOsd) {
    activities.push({ kind: "osd", target: "brightness", level: e.payload.level, muted: false });
  }
});

void listen<{ app: string; title: string; body: string; icon: string | null }>("notification:new", (e) => {
  if (cfg().notifications) activities.push({ kind: "notification", ...e.payload });
});

// One quiet look for a new release a little after startup; the update
// itself is installed from Settings, never without the user asking.
if (IS_ISLAND && !import.meta.env.DEV) {
  setTimeout(() => {
    void findUpdate()
      .then((u) => {
        if (!u) return;
        activities.push({
          kind: "notification",
          app: "Islet",
          title: `Update available: v${u.version}`,
          body: "Open Settings › Updates to install it.",
          icon: null,
        });
      })
      .catch(() => {});
  }, 15_000);
}

media.onChange((prev, next) => {
  if (!cfg().media || !next.active || !next.playing) return;
  const newTrack = !prev || prev.title !== next.title || prev.artist !== next.artist;
  const resumed = !!prev && !prev.playing;
  if (newTrack || resumed) activities.push({ kind: "media" });
});

// Keep the Rust volume-key hook in step with the setting.
$effect.root(() => {
  $effect(() => {
    if (!activityConfig.loaded || !IS_ISLAND) return;
    void setVolumeOsd(activityConfig.value.volumeOsd);
  });
});
