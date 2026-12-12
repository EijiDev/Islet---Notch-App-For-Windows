import { getCurrentWindow } from "@tauri-apps/api/window";

/** Label of the window this script runs in ("island", "onboarding", …).
 *  Island data modules are also imported by the onboarding previews;
 *  side effects that must happen once (timer completion, the volume
 *  hook) are gated on this. */
export const WINDOW_LABEL = getCurrentWindow().label;
export const IS_ISLAND = WINDOW_LABEL === "island";
