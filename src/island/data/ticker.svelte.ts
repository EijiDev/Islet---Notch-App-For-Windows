import type { IconName } from "../../lib/Icon.svelte";
import { formatClock } from "../../lib/format";
import { battery } from "./battery.svelte";
import { focus, remaining, pomodoroLabel } from "./focus.svelte";
import { media } from "./media.svelte";
import { weather } from "./weather.svelte";

export interface TickerItem {
  id: string;
  icon: IconName;
  text: string;
  urgent?: boolean;
}

// What the header's status rail may say, most urgent first. Only things
// that are *relevant right now* appear; an empty list means the rail is
// blank rather than filled with filler. (Calendar events would slot in
// here; there's no calendar source in the app yet.)
export function tickerItems(now: number): TickerItem[] {
  const items: TickerItem[] = [];

  if (battery.low) {
    items.push({ id: "battery", icon: "battery", text: `Battery low · ${battery.percent}%`, urgent: true });
  }

  const alert = weather.alert;
  if (alert) items.push({ id: "rain", icon: "rain", text: alert.text, urgent: true });

  const f = focus.value;
  if (f.pomodoro.timer.endsAt !== null) {
    items.push({
      id: "pomodoro",
      icon: "timer",
      text: `${pomodoroLabel(f.pomodoro.phase)} · ${formatClock(remaining(f.pomodoro.timer, now))} left`,
    });
  }
  const next = f.timers
    .filter((t) => t.endsAt !== null)
    .sort((a, b) => a.endsAt! - b.endsAt!)[0];
  if (next) {
    items.push({ id: `timer-${next.id}`, icon: "timer", text: `${next.label} · ${formatClock(remaining(next, now))}` });
  }

  const m = media.state;
  if (m?.active && m.playing && m.title) {
    items.push({ id: "media", icon: "music", text: m.artist ? `${m.title} — ${m.artist}` : m.title });
  }

  return items;
}
