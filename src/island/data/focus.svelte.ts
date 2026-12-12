import { untrack } from "svelte";
import { emit } from "@tauri-apps/api/event";
import { Persisted } from "../../lib/persisted.svelte";
import { uid } from "../../lib/format";
import { activities } from "./activities.svelte";
import { activityConfig } from "../../lib/activityConfig.svelte";
import { IS_ISLAND } from "../../lib/windowLabel";

// All timers are stored as wall-clock timestamps (endsAt / startedAt), not
// as ticking counters. That makes them correct after the panel collapses
// (components unmount), after the PC sleeps, and across app restarts, and
// it means nothing has to tick unless something is on screen.

export interface Countdown {
  id: string;
  label: string;
  durationMs: number;
  /** Set while running. */
  endsAt: number | null;
  /** Set while paused / idle. */
  remainingMs: number;
}

export type PomodoroPhase = "focus" | "short" | "long";

interface FocusState {
  pomodoro: {
    phase: PomodoroPhase;
    round: number; // completed focus sessions in the current cycle
    minutes: Record<PomodoroPhase, number>;
    timer: Countdown;
  };
  stopwatch: { startedAt: number | null; accumulatedMs: number; laps: number[] };
  timers: Countdown[];
}

const DEFAULT_MINUTES: Record<PomodoroPhase, number> = { focus: 25, short: 5, long: 15 };

function countdown(label: string, minutes: number): Countdown {
  const ms = minutes * 60_000;
  return { id: uid(), label, durationMs: ms, endsAt: null, remainingMs: ms };
}

export const focus = new Persisted<FocusState>("focus", {
  pomodoro: {
    phase: "focus",
    round: 0,
    minutes: { ...DEFAULT_MINUTES },
    timer: countdown("Focus", DEFAULT_MINUTES.focus),
  },
  stopwatch: { startedAt: null, accumulatedMs: 0, laps: [] },
  timers: [],
});

// --- shared clock ------------------------------------------------------------

/** Current time, ticking only while some view is subscribed. */
class Ticker {
  now = $state(Date.now());
  #subs = 0;
  #timer: ReturnType<typeof setInterval> | null = null;

  subscribe(): () => void {
    if (++this.#subs === 1) {
      this.now = Date.now();
      this.#timer = setInterval(() => (this.now = Date.now()), 100);
    }
    return () => {
      if (--this.#subs === 0 && this.#timer) {
        clearInterval(this.#timer);
        this.#timer = null;
      }
    };
  }
}

export const ticker = new Ticker();

export function remaining(c: Countdown, now: number): number {
  return c.endsAt !== null ? Math.max(0, c.endsAt - now) : c.remainingMs;
}

// --- completion scheduling -----------------------------------------------------

const scheduled = new Map<string, ReturnType<typeof setTimeout>>();

function schedule(c: Countdown, onDone: () => void) {
  clearTimeout(scheduled.get(c.id));
  scheduled.delete(c.id);
  // Only the island fires completions; preview windows just render state.
  if (c.endsAt === null || !IS_ISLAND) return;
  const delay = Math.max(0, c.endsAt - Date.now());
  scheduled.set(
    c.id,
    setTimeout(() => {
      scheduled.delete(c.id);
      onDone();
    }, delay)
  );
}

function announce(label: string, pomodoro: boolean) {
  void emit("timer:done", { label });
  if (activityConfig.value.timer) activities.push({ kind: "timer", label, pomodoro });
}

// --- countdown controls --------------------------------------------------------

export function start(c: Countdown, onDone: () => void) {
  if (c.endsAt !== null) return;
  if (c.remainingMs <= 0) c.remainingMs = c.durationMs;
  c.endsAt = Date.now() + c.remainingMs;
  schedule(c, onDone);
}

export function pause(c: Countdown) {
  if (c.endsAt === null) return;
  c.remainingMs = Math.max(0, c.endsAt - Date.now());
  c.endsAt = null;
  schedule(c, () => {});
}

export function reset(c: Countdown) {
  c.endsAt = null;
  c.remainingMs = c.durationMs;
  schedule(c, () => {});
}

// --- pomodoro --------------------------------------------------------------------

const PHASE_LABEL: Record<PomodoroPhase, string> = {
  focus: "Focus",
  short: "Short break",
  long: "Long break",
};

export function pomodoroDone() {
  const p = focus.value.pomodoro;
  announce(PHASE_LABEL[p.phase], true);
  let next: PomodoroPhase;
  if (p.phase === "focus") {
    p.round += 1;
    next = p.round % 4 === 0 ? "long" : "short";
  } else {
    next = "focus";
  }
  setPomodoroPhase(next);
}

export function setPomodoroPhase(phase: PomodoroPhase) {
  const p = focus.value.pomodoro;
  // Cancel the outgoing timer's completion callback, or switching phase
  // mid-run would later fire pomodoroDone for a timer that's gone.
  clearTimeout(scheduled.get(p.timer.id));
  scheduled.delete(p.timer.id);
  p.phase = phase;
  p.timer = countdown(PHASE_LABEL[phase], p.minutes[phase]);
  schedule(p.timer, () => {});
}

export function pomodoroLabel(phase: PomodoroPhase) {
  return PHASE_LABEL[phase];
}

// --- custom timers -----------------------------------------------------------------

export function timerDone(id: string) {
  const t = focus.value.timers.find((x) => x.id === id);
  if (!t) return;
  announce(t.label, false);
  t.endsAt = null;
  t.remainingMs = t.durationMs;
}

export function addTimer(label: string, minutes: number) {
  const t = countdown(label || `${minutes} min timer`, minutes);
  focus.value.timers.push(t);
  return t;
}

export function removeTimer(id: string) {
  const t = focus.value.timers.find((x) => x.id === id);
  if (t) reset(t);
  focus.value.timers = focus.value.timers.filter((x) => x.id !== id);
}

// --- stopwatch -----------------------------------------------------------------------

export function stopwatchElapsed(now: number): number {
  const s = focus.value.stopwatch;
  return s.accumulatedMs + (s.startedAt !== null ? now - s.startedAt : 0);
}

export function stopwatchToggle() {
  const s = focus.value.stopwatch;
  if (s.startedAt === null) {
    s.startedAt = Date.now();
  } else {
    s.accumulatedMs += Date.now() - s.startedAt;
    s.startedAt = null;
  }
}

export function stopwatchLap() {
  focus.value.stopwatch.laps.unshift(stopwatchElapsed(Date.now()));
}

export function stopwatchReset() {
  focus.value.stopwatch = { startedAt: null, accumulatedMs: 0, laps: [] };
}

// --- restore after load ----------------------------------------------------------------

// Running timers survive restarts via their endsAt timestamp; re-arm their
// completion callbacks once the persisted state has been read. A timer that
// expired while the app was closed fires immediately.
let restored = false;
$effect.root(() => {
  $effect(() => {
    if (!focus.loaded || restored) return;
    restored = true;
    untrack(() => {
      schedule(focus.value.pomodoro.timer, pomodoroDone);
      for (const t of focus.value.timers) schedule(t, () => timerDone(t.id));
    });
  });
});
