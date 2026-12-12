import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

// In-app updates. The app reads latest.json from the newest GitHub release
// (see plugins.updater in tauri.conf.json); the installer it points to is
// signed with the project's updater key, and the plugin refuses anything
// whose signature does not match the public key baked into the app.

/** The newer release, or null when this copy is already up to date. */
export async function findUpdate(): Promise<Update | null> {
  return check();
}

/**
 * Downloads and runs the new installer, then restarts into it.
 * `onProgress` gets a 0..1 fraction (or null while the size is unknown).
 */
export async function installUpdate(update: Update, onProgress?: (f: number | null) => void): Promise<void> {
  let total = 0;
  let got = 0;
  await update.downloadAndInstall((e) => {
    if (e.event === "Started") {
      total = e.data.contentLength ?? 0;
      onProgress?.(total ? 0 : null);
    } else if (e.event === "Progress") {
      got += e.data.chunkLength;
      onProgress?.(total ? Math.min(1, got / total) : null);
    } else if (e.event === "Finished") {
      onProgress?.(1);
    }
  });
  await relaunch();
}
