import { Persisted } from "./persisted.svelte";

// Which live activities may expand the pill. Shared by the island (which
// acts on it) and the Settings window (which edits it); kept in sync
// across windows by Persisted's `store:changed` handling.
export interface ActivityConfig {
  media: boolean;
  charging: boolean;
  /** Replaces the Windows volume flyout via a volume-key hook. */
  volumeOsd: boolean;
  brightnessOsd: boolean;
  notifications: boolean;
  timer: boolean;
}

export const activityConfig = new Persisted<ActivityConfig>("activities.config", {
  media: true,
  charging: true,
  volumeOsd: true,
  brightnessOsd: true,
  // Off until the user grants Windows notification access.
  notifications: false,
  timer: true,
});
