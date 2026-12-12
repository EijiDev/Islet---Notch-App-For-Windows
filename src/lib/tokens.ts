// Single source of truth for the design system. Both island and taskbar
// windows import this module; theme.ts turns it into CSS custom properties
// so there's exactly one place that defines "what the product looks like."
//
// Visual rules (global, every window incl. the taskbar):
// * Surfaces are pure neutral grays (R = G = B) in EVERY theme; cards blend
//   into a near-black panel (~8% lightness apart). No borders, outlines,
//   gradients, grain, glows or drop shadows on surfaces.
// * Icons are neutral: muted (#8a8a8a) at rest, text (#f2f2f2) on hover or
//   when active. Never accent-colored.
// * The accent is a small touch only: filled data, live dots, the active
//   indicator dot, selected chips / toggles / slider tracks, one primary
//   button per view and the dock "+". Themes change ONLY the accent (plus
//   per-theme charging / low / focus colors). The accent is still *living*
//   (state-driven, crossfaded via a registered CSS custom property).
// * Numbers in a mono display face so values never jitter.
//
// No component hardcodes a color: everything reads these tokens as CSS
// custom properties (theme.ts writes them; theme.css documents the names).

export type Finish = "solid" | "metal" | "glass" | "gradient";

export interface ColorTokens {
  /** Panel / window / taskbar background. */
  bg: string;
  /** Cards: a subtle step up from bg so they blend into the black. */
  card: string;
  /** Dock bar. */
  dock: string;
  /** Inset layer: inputs, list rows, secondary buttons ("wells"). */
  well: string;
  /** Hover state of wells / buttons. */
  hover: string;
  /** Neutral "selected" fill: active dock square, selected list row. */
  active: string;
  /** Header section-icon tile. */
  iconTile: string;
  /** Inactive track: unfilled segments, rings, dots. */
  track: string;
  /** Hairline dividers (never card borders). */
  border: string;
  /** The single allowed edge: a 1px top highlight on the panel. */
  highlight: string;
  /** Keyboard focus ring (neutral, never accent). */
  focusRing: string;
  /** Text/icons drawn on an accent fill (primary button). */
  onAccent: string;
  /** User-chosen idle accent (Settings). State accents below override it. */
  accent: string;
  text: string;
  textMuted: string;
  danger: string;
  /** The notch's soft shadow against the desktop (not used in-app). */
  notchShadow: string;
  /** Screen-ruler overlay dimming. */
  scrim: string;
  /** Default color offered for Message banners. */
  bannerDefault: string;
}

/** Semantic accents: what the accent means right now. */
export interface AccentStateTokens {
  idle: string; // falls back to color.accent (user setting)
  focus: string; // a timer is running
  charging: string;
  lowBattery: string; // < 20%, on battery
  // media: sampled from album art at runtime
}

export interface RadiusTokens {
  island: number; // px — the collapsed pill / expanded panel outer radius
  card: number; // px — widgets, buttons, chips, dock items
  pill: number; // px — small chips (engine selector, tags)
}

export interface SpacingTokens {
  /** Gap between cards in a view grid. */
  grid: number;
  xs: number;
  sm: number;
  md: number;
  lg: number;
  xl: number;
}

export interface TypographyTokens {
  fontFamily: string;
  /** Every number: values, clocks, percentages, axes. */
  fontMono: string;
  sizeXs: number;
  sizeSm: number;
  sizeMd: number;
  sizeLg: number;
  sizeXl: number;
  weightRegular: number;
  weightMedium: number;
  weightBold: number;
}

// Stiffness/damping pairs (not durations) — these feed Svelte's `Spring`
// directly, which is why they're expressed as physical parameters.
export interface MotionSpring {
  stiffness: number;
  damping: number;
}

export interface MotionTokens {
  morph: MotionSpring; // pill <-> panel "pour"
  snappy: MotionSpring; // hover states, small UI reactions
  gentle: MotionSpring; // live activity expand/collapse
  /** Dock indicator: leading edge (fast, slight overshoot) / trailing edge. */
  liquidLead: MotionSpring;
  liquidTrail: MotionSpring;
  accentFadeMs: number;
  pressMs: number;
  pressScale: number;
  tabSlidePx: number;
  odometerMs: number;
}

/** The notch / "pour" silhouette (see src/island/notch.ts). */
export interface ShapeTokens {
  /** Concave "ear" fillet where the notch meets the screen's top edge. */
  ear: number;
  /** Collapsed notch height and bottom-corner radius. */
  notchHeight: number;
  notchRadius: number;
  /** Soft shadow room around the shape (window margin), px. */
  shadowX: number;
  shadowBottom: number;
  neckWidth: number;
  neckHeight: number;
  /** Concave fillet where the neck meets the panel body. */
  neckFillet: number;
  /** Bezier handle factor; 0.55 ≈ circle, higher = squircle-ish. */
  squircle: number;
}

export interface VizTokens {
  /** Cells in a segmented capsule bar. */
  segments: number;
  segmentGap: number; // px
  dialTicks: number;
  /** Running-app indicator cells (taskbar). */
  appIndicatorCells: number;
}

export interface DesignTokens {
  color: ColorTokens;
  accentStates: AccentStateTokens;
  radius: RadiusTokens;
  spacing: SpacingTokens;
  typography: TypographyTokens;
  motion: MotionTokens;
  shape: ShapeTokens;
  viz: VizTokens;
  finish: Finish;
}

// Base theme — overridden at runtime by Settings pushed from Rust
// (see src/lib/theme.ts applyTokens()), never mutated directly here.
export const baseTokens: DesignTokens = {
  color: {
    bg: "#030303",
    card: "#161616",
    dock: "#141414",
    well: "#222222",
    hover: "#2c2c2c",
    active: "#2a2a2a",
    iconTile: "#1e1e1e",
    track: "#2a2a2a",
    border: "#262626",
    highlight: "rgba(255, 255, 255, 0.06)",
    focusRing: "rgba(242, 242, 242, 0.5)",
    onAccent: "#0b0b0b",
    accent: "#e8e8e8",
    text: "#f2f2f2",
    textMuted: "#8a8a8a",
    danger: "#ff4d4d",
    notchShadow: "rgba(0, 0, 0, 0.42)",
    scrim: "rgba(0, 0, 0, 0.14)",
    bannerDefault: "#ff6b1a",
  },
  accentStates: {
    idle: "#e8e8e8",
    focus: "#ffb020",
    charging: "#3ddc97",
    lowBattery: "#ff4d4d",
  },
  radius: {
    island: 28,
    card: 16,
    pill: 999,
  },
  spacing: {
    grid: 10,
    xs: 4,
    sm: 8,
    md: 12,
    lg: 20,
    xl: 32,
  },
  typography: {
    fontFamily: "'Inter Variable', 'Inter', system-ui, sans-serif",
    fontMono: "'JetBrains Mono Variable', 'JetBrains Mono', ui-monospace, monospace",
    sizeXs: 11,
    sizeSm: 13,
    sizeMd: 15,
    sizeLg: 18,
    sizeXl: 24,
    weightRegular: 400,
    weightMedium: 500,
    weightBold: 700,
  },
  motion: {
    morph: { stiffness: 0.2, damping: 0.72 },
    snappy: { stiffness: 0.35, damping: 0.9 },
    gentle: { stiffness: 0.15, damping: 0.82 },
    liquidLead: { stiffness: 0.32, damping: 0.62 },
    liquidTrail: { stiffness: 0.16, damping: 0.78 },
    accentFadeMs: 400,
    pressMs: 80,
    pressScale: 0.97,
    tabSlidePx: 6,
    odometerMs: 420,
  },
  shape: {
    ear: 8,
    notchHeight: 32,
    notchRadius: 14,
    shadowX: 10,
    shadowBottom: 14,
    neckWidth: 200,
    neckHeight: 26,
    neckFillet: 12,
    squircle: 0.62,
  },
  viz: {
    segments: 20,
    segmentGap: 2,
    dialTicks: 60,
    appIndicatorCells: 3,
  },
  finish: "glass",
};

// --- Themes ---------------------------------------------------------------------
//
// A theme is ONLY an accent (+ accentSoft) and its state colors; surfaces
// are the same neutral grays everywhere. State colors (charging / low
// battery / focus) are chosen per theme so they never collide with that
// theme's accent: e.g. Lagoon's accent is teal, so its charging color is
// lime, not teal.

export type ThemeId = "graphite" | "volt" | "amethyst" | "lagoon" | "champagne" | "sakura";

export interface ThemePalette {
  id: ThemeId;
  name: string;
  description: string;
  accent: string;
  /** Accent at 14%: soft fills (selected chips). */
  accentSoft: string;
  charging: string;
  low: string;
  focus: string;
}

const soft = (hex: string) => {
  const n = parseInt(hex.slice(1), 16);
  return `rgba(${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}, 0.14)`;
};

function theme(t: Omit<ThemePalette, "accentSoft">): ThemePalette {
  return { ...t, accentSoft: soft(t.accent) };
}

export const THEMES: Record<ThemeId, ThemePalette> = {
  graphite: theme({
    id: "graphite", name: "Graphite", description: "Monochrome, calm",
    accent: "#e8e8e8", charging: "#4ade80", low: "#ff5a5a", focus: "#f5b544",
  }),
  volt: theme({
    id: "volt", name: "Volt", description: "Sharp and techy",
    accent: "#c6f432", charging: "#5eead4", low: "#ff5470", focus: "#ffb020",
  }),
  amethyst: theme({
    id: "amethyst", name: "Amethyst", description: "Moody and elegant",
    accent: "#a78bfa", charging: "#4ade80", low: "#fb7185", focus: "#fbbf24",
  }),
  lagoon: theme({
    id: "lagoon", name: "Lagoon", description: "Cool and clean",
    accent: "#2dd4bf", charging: "#a3e635", low: "#ff6b6b", focus: "#fbbf24",
  }),
  champagne: theme({
    id: "champagne", name: "Champagne", description: "Premium and warm",
    accent: "#e6c07b", charging: "#6ee7b7", low: "#f87171", focus: "#7dd3fc",
  }),
  sakura: theme({
    id: "sakura", name: "Sakura", description: "Soft and playful",
    accent: "#ff7a9a", charging: "#6ee7b7", low: "#ff9f1c", focus: "#c4b5fd",
  }),
};

export const THEME_ORDER: ThemeId[] = ["graphite", "volt", "amethyst", "lagoon", "champagne", "sakura"];

/** CSS custom properties for a theme, for scoping it to an element (the
 *  theme picker's previews). Only accent values: surfaces never change. */
export function themeVars(t: ThemePalette): Record<string, string> {
  return {
    "--color-accent": t.accent,
    "--accent-idle": t.accent,
    "--accent-soft": t.accentSoft,
    "--accent-charging": t.charging,
    "--accent-low": t.low,
    "--accent-focus": t.focus,
  };
}
