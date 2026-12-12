import { listen } from "@tauri-apps/api/event";
import { clipboardList, type ClipEntry } from "../../lib/ipc";

// Mirror of the Rust-side history. Listens for `clipboard:changed` for the
// lifetime of the island window, so the list is already current when the
// panel opens; there's no fetch-on-open delay.
class ClipboardData {
  entries = $state<ClipEntry[]>([]);

  constructor() {
    void this.refresh();
    void listen("clipboard:changed", () => void this.refresh());
  }

  async refresh() {
    this.entries = await clipboardList().catch(() => this.entries);
  }
}

export const clipboard = new ClipboardData();
