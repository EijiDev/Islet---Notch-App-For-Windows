import { media } from "./media.svelte";

// Lyrics for the track that's playing (Spotify or any app that reports to
// Windows media controls), from LRCLIB (https://lrclib.net): free, no key,
// time-synced LRC when available. Only the track's title, artist, album and
// length are sent, and only while a lyrics view is open (see `want`).

export interface LyricLine {
  /** Start time in ms. */
  t: number;
  text: string;
}

export type LyricsStatus = "idle" | "loading" | "synced" | "plain" | "instrumental" | "none" | "error";

interface Result {
  status: Exclude<LyricsStatus, "idle" | "loading">;
  lines: LyricLine[];
}

const API = "https://lrclib.net/api";
const CACHE_MAX = 60;

/** "[mm:ss.xx] text" lines → sorted LyricLine[] (a line may carry several stamps). */
export function parseLrc(lrc: string): LyricLine[] {
  const out: LyricLine[] = [];
  for (const raw of lrc.split(/\r?\n/)) {
    const stamps = [...raw.matchAll(/\[(\d+):(\d+(?:\.\d+)?)\]/g)];
    if (!stamps.length) continue;
    const text = raw.replace(/\[[^\]]*\]/g, "").trim();
    for (const m of stamps) out.push({ t: Math.round((Number(m[1]) * 60 + Number(m[2])) * 1000), text });
  }
  return out.sort((a, b) => a.t - b.t);
}

interface LrclibTrack {
  trackName?: string;
  artistName?: string;
  duration?: number;
  instrumental?: boolean;
  plainLyrics?: string | null;
  syncedLyrics?: string | null;
}

function toResult(r: LrclibTrack): Result {
  if (r.syncedLyrics) {
    const lines = parseLrc(r.syncedLyrics);
    if (lines.length) return { status: "synced", lines };
  }
  if (r.plainLyrics) {
    return { status: "plain", lines: r.plainLyrics.split(/\r?\n/).map((text) => ({ t: 0, text: text.trim() })) };
  }
  if (r.instrumental) return { status: "instrumental", lines: [] };
  return { status: "none", lines: [] };
}

/** Spotify and others add " - Remastered 2011", "(feat. X)" etc.; LRCLIB matches better without. */
function cleanTitle(title: string): string {
  return title
    .replace(/\s+-\s+(.*remaster.*|.*version.*|.*edit.*|live.*|mono|stereo)$/i, "")
    .replace(/\s*[([](feat\.?|ft\.?|with)\s[^)\]]*[)\]]/gi, "")
    .trim();
}

async function lookup(title: string, artist: string, album: string, durationMs: number, signal: AbortSignal): Promise<Result> {
  const duration = Math.round(durationMs / 1000);
  // 1. Exact signature match (fast, cached on LRCLIB's side).
  if (duration > 0) {
    const p = new URLSearchParams({ track_name: title, artist_name: artist, duration: String(duration) });
    if (album) p.set("album_name", album);
    const res = await fetch(`${API}/get?${p}`, { signal });
    if (res.ok) {
      const r = toResult((await res.json()) as LrclibTrack);
      if (r.status !== "none") return r;
    } else if (res.status !== 404) {
      throw new Error(`lrclib ${res.status}`);
    }
  }
  // 2. Search, preferring synced lyrics and the closest length.
  const p = new URLSearchParams({ track_name: cleanTitle(title), artist_name: artist });
  const res = await fetch(`${API}/search?${p}`, { signal });
  if (!res.ok) throw new Error(`lrclib ${res.status}`);
  const hits = ((await res.json()) as LrclibTrack[]).filter((h) => h.syncedLyrics || h.plainLyrics || h.instrumental);
  if (!hits.length) return { status: "none", lines: [] };
  const off = (h: LrclibTrack) => (duration > 0 && h.duration ? Math.abs(h.duration - duration) : 0);
  const near = hits.filter((h) => off(h) <= 3);
  const pool = near.length ? near : hits;
  pool.sort((a, b) => Number(!!b.syncedLyrics) - Number(!!a.syncedLyrics) || off(a) - off(b));
  return toResult(pool[0]);
}

class Lyrics {
  status = $state<LyricsStatus>("idle");
  lines = $state<LyricLine[]>([]);
  /** Key of the track the current lines belong to. */
  key = $state("");

  #cache = new Map<string, Result>();
  #abort: AbortController | null = null;
  #wanted = 0;

  constructor() {
    $effect.root(() => {
      $effect(() => {
        const s = media.state;
        const key = s && s.active && s.title ? `${s.title}\u0000${s.artist}\u0000${Math.round(s.durationMs / 1000)}` : "";
        if (this.#wantedState && key !== this.key) void this.#load(key);
      });
    });
  }

  // Reactive mirror of #wanted so the effect re-runs when a view opens.
  #wantedState = $state(false);

  /** A view that shows lyrics calls this while mounted; returns the release. */
  want(): () => void {
    this.#wanted++;
    this.#wantedState = true;
    return () => {
      this.#wanted = Math.max(0, this.#wanted - 1);
      if (!this.#wanted) this.#wantedState = false;
    };
  }

  /** Retry after an error (or a "none" that might have been a typo upstream). */
  retry() {
    this.#cache.delete(this.key);
    const k = this.key;
    this.key = "";
    void this.#load(k);
  }

  async #load(key: string) {
    this.#abort?.abort();
    this.key = key;
    if (!key) {
      this.status = "idle";
      this.lines = [];
      return;
    }
    const hit = this.#cache.get(key);
    if (hit) {
      this.status = hit.status;
      this.lines = hit.lines;
      return;
    }
    const s = media.state!;
    const ctl = new AbortController();
    this.#abort = ctl;
    this.status = "loading";
    this.lines = [];
    try {
      const r = await lookup(s.title, s.artist, s.album, s.durationMs, ctl.signal);
      if (ctl.signal.aborted) return;
      this.#cache.set(key, r);
      if (this.#cache.size > CACHE_MAX) this.#cache.delete(this.#cache.keys().next().value!);
      this.status = r.status;
      this.lines = r.lines;
    } catch {
      if (!ctl.signal.aborted) this.status = "error";
    }
  }

  /** Index of the line being sung at `posMs` (-1 before the first line). */
  indexAt(posMs: number): number {
    const l = this.lines;
    let lo = 0, hi = l.length - 1, ans = -1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (l[mid].t <= posMs) { ans = mid; lo = mid + 1; } else hi = mid - 1;
    }
    return ans;
  }
}

export const lyrics = new Lyrics();
