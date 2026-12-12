import { listen } from "@tauri-apps/api/event";
import { getBatteryStatus } from "../../lib/ipc";

// Battery level + AC state for the header glyph, the living accent and
// the ticker. AC changes arrive as events (power_events.rs); the level
// itself has no cheap change event, so it's re-read once a minute, which
// is plenty for a 20%-threshold warning.
class BatteryData {
  present = $state(false);
  percent = $state(100);
  acOnline = $state(false);

  constructor() {
    void this.refresh();
    setInterval(() => void this.refresh(), 60_000);
    void listen<{ acOnline: boolean; percent: number | null }>("power:changed", (e) => {
      this.acOnline = e.payload.acOnline;
      if (e.payload.percent !== null) this.percent = e.payload.percent;
    });
  }

  async refresh() {
    try {
      const s = await getBatteryStatus();
      this.present = true;
      this.percent = Math.round(s.percent);
      this.acOnline = s.charging; // ACLineStatus == 1
    } catch {
      this.present = false; // desktop / no battery
    }
  }

  get charging(): boolean {
    return this.present && this.acOnline && this.percent < 100;
  }

  get low(): boolean {
    return this.present && !this.acOnline && this.percent < 20;
  }
}

export const battery = new BatteryData();
