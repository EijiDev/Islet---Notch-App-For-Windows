import { Persisted } from "../../lib/persisted.svelte";
import type { IconName } from "../../lib/Icon.svelte";

// Open-Meteo: free, no API key, CORS-enabled, so the webview fetches it
// directly with no Rust proxy. Location is chosen by the user via
// Open-Meteo's geocoding search rather than IP geolocation (which would
// send the user's IP to yet another third party) or WinRT Geolocator
// (which needs the Windows location permission prompt).
//
// Refresh policy: the last response is cached on disk (shown instantly
// on start), and refreshed when older than 15 min. The staleness check
// runs on a 1-minute timer, and JS timers don't fire while the PC is
// asleep, so nothing is fetched during sleep; after wake, the first tick
// refreshes once.
//
// Times: Open-Meteo returns location-local wall times without an offset
// ("2026-12-11T06:12"). They're handled as "naive" ms (parsed as UTC) and
// compared against now shifted by the location's utc_offset_seconds, so
// the sun arc and "now" marker are right even for a city in another zone.

export interface Place {
  name: string;
  admin?: string;
  country?: string;
  latitude: number;
  longitude: number;
}

export interface Weather {
  fetchedAt: number;
  unit: "celsius" | "fahrenheit";
  utcOffset: number; // seconds
  current: {
    temp: number;
    feels: number;
    code: number;
    wind: number;
    windDir: number;
    humidity: number;
    uv: number;
    isDay: boolean;
  };
  hourly: { time: string; temp: number; code: number; precip: number }[];
  daily: { date: string; max: number; min: number; code: number; sunrise: string; sunset: string }[];
}

const STALE_MS = 15 * 60_000;

export const weatherPlace = new Persisted<Place | null>("weather.place", null);
export const weatherUnit = new Persisted<"celsius" | "fahrenheit">("weather.unit", "celsius");
const cache = new Persisted<Weather | null>("weather.cache", null, 0);

/** Location-local wall time as naive ms. */
export const naiveMs = (iso: string) => Date.parse(iso.length <= 10 ? `${iso}T00:00:00Z` : `${iso}:00Z`);

class WeatherData {
  error = $state<string | null>(null);
  loading = $state(false);

  get data(): Weather | null {
    return cache.value;
  }

  set data(v: Weather | null) {
    cache.value = v;
  }

  /** "Now" in location-local naive ms. */
  nowNaive(now = Date.now()): number {
    return now + (this.data?.utcOffset ?? 0) * 1000;
  }

  async refresh(force = false) {
    const place = weatherPlace.value;
    if (!place || this.loading) return;
    const d = this.data;
    if (!force && d && d.unit === weatherUnit.value && Date.now() - d.fetchedAt < STALE_MS) return;
    this.loading = true;
    this.error = null;
    try {
      const params = new URLSearchParams({
        latitude: String(place.latitude),
        longitude: String(place.longitude),
        current:
          "temperature_2m,apparent_temperature,weather_code,wind_speed_10m,wind_direction_10m,relative_humidity_2m,uv_index,is_day",
        hourly: "temperature_2m,weather_code,precipitation_probability",
        daily: "weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset",
        forecast_days: "5",
        forecast_hours: "12",
        timezone: "auto",
        temperature_unit: weatherUnit.value,
      });
      const res = await fetch(`https://api.open-meteo.com/v1/forecast?${params}`);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const j = await res.json();
      this.data = {
        fetchedAt: Date.now(),
        unit: weatherUnit.value,
        utcOffset: j.utc_offset_seconds ?? 0,
        current: {
          temp: j.current.temperature_2m,
          feels: j.current.apparent_temperature,
          code: j.current.weather_code,
          wind: j.current.wind_speed_10m,
          windDir: j.current.wind_direction_10m ?? 0,
          humidity: j.current.relative_humidity_2m,
          uv: j.current.uv_index ?? 0,
          isDay: j.current.is_day === 1,
        },
        hourly: j.hourly.time.map((t: string, i: number) => ({
          time: t,
          temp: j.hourly.temperature_2m[i],
          code: j.hourly.weather_code[i],
          precip: j.hourly.precipitation_probability?.[i] ?? 0,
        })),
        daily: j.daily.time.map((d: string, i: number) => ({
          date: d,
          max: j.daily.temperature_2m_max[i],
          min: j.daily.temperature_2m_min[i],
          code: j.daily.weather_code[i],
          sunrise: j.daily.sunrise[i],
          sunset: j.daily.sunset[i],
        })),
      };
    } catch (e) {
      this.error = "Couldn't load weather";
      console.warn("[weather]", e);
    } finally {
      this.loading = false;
    }
  }

  /** "Rain likely around 10 PM" if precipitation chance > 60% within 2 h. */
  get alert(): { text: string; at: string } | null {
    const d = this.data;
    if (!d) return null;
    const now = this.nowNaive();
    const hit = d.hourly.find((h) => {
      const t = naiveMs(h.time);
      return t + 3_600_000 > now && t <= now + 2 * 3_600_000 && h.precip > 60;
    });
    if (!hit) return null;
    const at = formatNaiveHour(naiveMs(hit.time));
    const snow = describe(hit.code).icon === "snow";
    return { text: `${snow ? "Snow" : "Rain"} likely around ${at}`, at };
  }
}

export const weather = new WeatherData();

/** UI state shared by the Weather tab and its header pills. */
export const weatherUi = $state({ picking: false });

// Background staleness check (see refresh policy above).
setInterval(() => void weather.refresh(), 60_000);

export function formatNaiveHour(ms: number): string {
  const d = new Date(ms);
  return d.toLocaleTimeString([], { hour: "numeric", timeZone: "UTC" });
}

export function formatNaiveTime(ms: number): string {
  const d = new Date(ms);
  return d.toLocaleTimeString([], { hour: "numeric", minute: "2-digit", timeZone: "UTC" });
}

export async function searchPlaces(query: string): Promise<Place[]> {
  if (query.trim().length < 2) return [];
  const params = new URLSearchParams({ name: query.trim(), count: "6", language: "en", format: "json" });
  const res = await fetch(`https://geocoding-api.open-meteo.com/v1/search?${params}`);
  if (!res.ok) return [];
  const j = await res.json();
  return (j.results ?? []).map((r: any) => ({
    name: r.name,
    admin: r.admin1,
    country: r.country,
    latitude: r.latitude,
    longitude: r.longitude,
  }));
}

export type Sky = "clear-day" | "clear-night" | "rain" | "cloudy";

// WMO weather interpretation codes -> label + icon + sky tint family.
export function describe(code: number, isDay = true): { label: string; icon: IconName; sky: Sky } {
  if (code === 0) {
    return isDay
      ? { label: "Clear", icon: "sun", sky: "clear-day" }
      : { label: "Clear night", icon: "moon", sky: "clear-night" };
  }
  if (code <= 2) return { label: "Partly cloudy", icon: "cloud", sky: isDay ? "cloudy" : "clear-night" };
  if (code === 3) return { label: "Overcast", icon: "cloud", sky: "cloudy" };
  if (code === 45 || code === 48) return { label: "Fog", icon: "fog", sky: "cloudy" };
  if (code >= 51 && code <= 57) return { label: "Drizzle", icon: "rain", sky: "rain" };
  if (code >= 61 && code <= 67) return { label: "Rain", icon: "rain", sky: "rain" };
  if (code >= 71 && code <= 77) return { label: "Snow", icon: "snow", sky: "cloudy" };
  if (code >= 80 && code <= 82) return { label: "Showers", icon: "rain", sky: "rain" };
  if (code === 85 || code === 86) return { label: "Snow showers", icon: "snow", sky: "cloudy" };
  if (code >= 95) return { label: "Thunderstorm", icon: "storm", sky: "rain" };
  return { label: "—", icon: "cloud", sky: "cloudy" };
}
