import { Persisted } from "../lib/persisted.svelte";

export type TabId =
  | "home"
  | "system"
  | "clipboard"
  | "notes"
  | "focus"
  | "files"
  | "battery"
  | "weather"
  | "clock"
  | "tools"
  | "links"
  | "message"
  | "stats"
  | "lyrics";

export const ALL_TABS: TabId[] = [
  "home",
  "lyrics",
  "system",
  "weather",
  "clock",
  "stats",
  "battery",
  "clipboard",
  "notes",
  "files",
  "links",
  "focus",
  "tools",
  "message",
];

// Dock groups, separated by thin dividers. Order within a group follows
// the user's dock order (editable via "+"); groups themselves are fixed.
export type GroupId = "glance" | "work" | "tools";
export const GROUPS: { id: GroupId; label: string; tabs: TabId[] }[] = [
  { id: "glance", label: "Glance", tabs: ["home", "lyrics", "system", "weather", "clock", "stats", "battery"] },
  { id: "work", label: "Work", tabs: ["clipboard", "notes", "files", "links", "focus"] },
  { id: "tools", label: "Tools", tabs: ["tools", "message"] },
];

export const groupOf = (t: TabId): GroupId => GROUPS.find((g) => g.tabs.includes(t))!.id;

const DEFAULT_DOCK: TabId[] = [
  "home",
  "lyrics",
  "system",
  "weather",
  "clock",
  "stats",
  "clipboard",
  "notes",
  "files",
  "links",
  "focus",
  "tools",
  "message",
];

/** Tabs shown in the dock, in the user's order (editable via "+"). */
export const dock = new Persisted<TabId[]>("island.dock", DEFAULT_DOCK);

// One-time: docks saved before the Lyrics tab existed get it right after
// Home, so existing users see the new tab without opening the dock editor.
const lyricsAdded = new Persisted<boolean>("island.dock.lyricsAdded", false);
$effect.root(() => {
  $effect(() => {
    if (!dock.loaded || !lyricsAdded.loaded || lyricsAdded.value) return;
    if (!dock.value.includes("lyrics")) {
      const next = [...dock.value];
      next.splice(next.indexOf("home") + 1, 0, "lyrics");
      dock.value = next;
    }
    lyricsAdded.value = true;
  });
});

/** Dock order as displayed: grouped, user order preserved within a group. */
export function displayOrder(): TabId[] {
  const order = dock.value;
  return GROUPS.flatMap((g) => order.filter((t) => g.tabs.includes(t)));
}

/** "Alt+1" … "Alt+9", "Alt+0" for the first ten displayed tabs. */
export function shortcutFor(tab: TabId): string | null {
  const i = displayOrder().indexOf(tab);
  if (i < 0 || i > 9) return null;
  return `Alt+${(i + 1) % 10}`;
}

class Nav {
  active = $state<TabId>("home");
  editingDock = $state(false);
  /** -1 = moved left, 1 = moved right; drives the tab slide direction. */
  direction = $state<-1 | 1>(1);

  go(tab: TabId) {
    const order = displayOrder();
    const from = order.indexOf(this.active);
    const to = order.indexOf(tab);
    if (from !== -1 && to !== -1 && to !== from) this.direction = to > from ? 1 : -1;
    this.active = tab;
    this.editingDock = false;
  }

  /** Alt+digit handler; returns true if it switched tabs. */
  goToShortcut(digit: number): boolean {
    const order = displayOrder();
    const tab = order[digit === 0 ? 9 : digit - 1];
    if (!tab) return false;
    this.go(tab);
    return true;
  }
}

export const nav = new Nav();
