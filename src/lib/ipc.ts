import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Settings } from "./theme";

export async function getSettings(): Promise<Settings> {
  return invoke<Settings>("get_settings");
}

export async function setSettings(settings: Settings): Promise<void> {
  return invoke("set_settings", { settings });
}

export function onSettingsChanged(
  cb: (settings: Settings) => void
): Promise<UnlistenFn> {
  return listen<Settings>("settings:changed", (event) => cb(event.payload));
}

export interface HitBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

// Pushes the island's current *visual* rect (in logical window-client
// coordinates) to the Rust-side WM_NCHITTEST subclass — see
// src-tauri/src/hittest.rs. Must be called whenever the pill/panel size
// changes (collapse <-> expand), not every animation frame.
export async function updateHitBounds(bounds: HitBounds): Promise<void> {
  return invoke("update_hit_bounds", { bounds });
}

// Resizes the real island HWND, keeping it horizontally centered on the
// work area with its top edge fixed. Called at morph start (grown to the
// union of collapsed/expanded footprints so content isn't clipped mid-
// animation) and morph end (snapped down to the exact final footprint).
export async function resizeIsland(width: number, height: number): Promise<void> {
  return invoke("resize_island", { width, height });
}

export async function getBatteryStatus(): Promise<{
  percent: number;
  charging: boolean;
}> {
  return invoke("get_battery_status");
}

// --- Phase 2 ---------------------------------------------------------------

export interface BatteryDetails {
  present: boolean;
  percent: number | null;
  acOnline: boolean;
  charging: boolean;
  healthPercent: number | null;
  designMwh: number | null;
  fullMwh: number | null;
  remainingMwh: number | null;
  rateMw: number | null;
  secondsRemaining: number | null;
  secondsToFull: number | null;
}

export const getBatteryDetails = () => invoke<BatteryDetails>("get_battery_details");

// Generic per-key JSON persistence (src-tauri/src/store.rs).
export const storeGet = <T>(key: string) => invoke<T | null>("store_get", { key });
export const storeSet = (key: string, value: unknown) => invoke<void>("store_set", { key, value });

export interface SystemStats {
  cpu: number;
  memUsed: number;
  memTotal: number;
  diskUsed: number;
  diskTotal: number;
  gpu: number | null;
  netRx: number;
  netTx: number;
}

export const getSystemStats = () => invoke<SystemStats>("get_system_stats");

// Screen time (src-tauri/src/usage.rs). Local only: nothing leaves the PC.
export interface AppUsage {
  /** AUMID for Store/packaged apps, else the exe path. */
  key: string;
  name: string;
  seconds: number;
  /** Cached PNG path (served via the asset protocol), null until extracted. */
  icon: string | null;
}
export interface AppsReport {
  apps: AppUsage[];
  total: number;
  /** The app being counted right now. */
  now: string | null;
}
export interface DayTotal {
  /** YYYY-MM-DD, local. */
  date: string;
  seconds: number;
}
/** scope: "today", "week" (last 7 days) or a "YYYY-MM-DD" date. */
export const usageApps = (scope: string) => invoke<AppsReport>("usage_apps", { scope });
/** Last 7 days, oldest first, today (live) last. */
export const usageWeek = () => invoke<DayTotal[]>("usage_week");
/** Fired when newly extracted app icons are ready. */
export const onUsageIcons = (cb: () => void): Promise<UnlistenFn> => listen("usage:icons", () => cb());
export const appIconSrc = (path: string) => convertFileSrc(path);

export interface ClipEntry {
  id: number;
  kind: "text" | "image";
  text?: string;
  thumb?: string;
  width: number;
  height: number;
  pinned: boolean;
  ts: number;
}
export const clipboardList = () => invoke<ClipEntry[]>("clipboard_list");
export const clipboardCopy = (id: number) => invoke<void>("clipboard_copy", { id });
export const clipboardPin = (id: number, pinned: boolean) =>
  invoke<void>("clipboard_pin", { id, pinned });
export const clipboardDelete = (id: number) => invoke<void>("clipboard_delete", { id });
export const clipboardClear = () => invoke<void>("clipboard_clear");

export const openUrl = (url: string) => invoke<void>("open_url", { url });
export const openPath = (path: string) => invoke<void>("open_path", { path });
export const revealPath = (path: string) => invoke<void>("reveal_path", { path });
export const startFileDrag = (paths: string[]) => invoke<void>("start_file_drag", { paths });
export const pickScreenColor = () => invoke<string>("pick_screen_color");
export const openRuler = () => invoke<void>("open_ruler");
export const closeRuler = () => invoke<void>("close_ruler");

// --- Phase 3: live activity sources -------------------------------------------

export interface MediaState {
  active: boolean;
  app: string;
  title: string;
  artist: string;
  album: string;
  playing: boolean;
  positionMs: number;
  durationMs: number;
  updatedAt: number;
  art: string | null;
  canPrev: boolean;
  canNext: boolean;
  canShuffle: boolean;
  canRepeat: boolean;
  canSeek: boolean;
  shuffle: boolean;
  repeat: "none" | "track" | "list";
}

export type MediaAction = "toggle" | "next" | "prev" | "shuffle" | "repeat" | `seek:${number}`;

export const mediaGet = () => invoke<MediaState>("media_get");
export const mediaControl = (action: MediaAction) => invoke<void>("media_control", { action });

export const setVolumeOsd = (enabled: boolean) => invoke<void>("set_volume_osd", { enabled });

export type NotificationAccess = "allowed" | "denied" | "unspecified" | "unavailable";
export const notificationsStatus = () => invoke<NotificationAccess>("notifications_status");
export const notificationsRequest = () => invoke<NotificationAccess>("notifications_request");

export const openSettingsWindow = () => invoke<void>("open_settings");

// --- Notch / onboarding ---------------------------------------------------------

/** The global toggle shortcut (registered in src-tauri/src/lib.rs). */
export const MAIN_SHORTCUT = "Ctrl+Alt+Space";

export const volumeStep = (up: boolean) => invoke<void>("volume_step", { up });
export const finishOnboarding = () => invoke<void>("finish_onboarding");
export const openOnboarding = () => invoke<void>("open_onboarding");
export const quitApp = () => invoke<void>("quit_app");


/** WebView2 memory target: low while the island is collapsed. */
export const islandMemory = (low: boolean) => invoke<void>("island_memory", { low });
