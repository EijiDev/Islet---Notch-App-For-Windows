import { baseTokens, THEMES, type DesignTokens, type Finish, type ThemeId } from "./tokens";

// Settings shape mirrors src-tauri/src/settings.rs::Settings exactly —
// this is the only override surface; everything else comes from baseTokens
// and the chosen theme palette.
export interface Settings {
  /** Idle accent. Picking a theme sets it to the theme's accent; the
   *  Settings window can still override it. */
  accent: string;
  finish: Finish;
  radiusIsland: number;
  radiusCard: number;
  theme: ThemeId;
  /** Opacity the closed notch dims to after 5 s idle (0.3–1). */
  notchOpacity: number;
  /** The taskbar (Phase 4) follows the island theme. */
  syncTaskbar: boolean;
  onboardingDone: boolean;
}

export const themeOf = (s: Pick<Settings, "theme">) => THEMES[s.theme] ?? THEMES.graphite;

export function mergeSettings(settings: Settings): DesignTokens {
  const t = themeOf(settings);
  return {
    ...baseTokens,
    // Surfaces are neutral in every theme; only the accent changes.
    color: { ...baseTokens.color, accent: settings.accent || t.accent },
    accentStates: {
      idle: settings.accent || t.accent,
      focus: t.focus,
      charging: t.charging,
      lowBattery: t.low,
    },
    radius: {
      ...baseTokens.radius,
      island: settings.radiusIsland,
      card: settings.radiusCard,
    },
    finish: settings.finish,
  };
}

// Writes every token onto :root as a CSS custom property. Called once on
// load and again whenever a `settings:changed` event arrives — this is the
// entire live-theming mechanism, no reload, no per-window divergence.
//
// `--color-accent` is the *live* accent. Windows without a state engine
// (settings, ruler, onboarding) just show the idle accent; the island's
// accent engine (src/island/data/accent.svelte.ts) overrides it per state.
export function applyTokens(tokens: DesignTokens, extra?: { notchOpacity?: number }): void {
  const root = document.documentElement.style;
  const px = (n: number) => `${n}px`;

  const c = tokens.color;
  root.setProperty("--color-bg", c.bg);
  root.setProperty("--color-card", c.card);
  root.setProperty("--color-dock", c.dock);
  root.setProperty("--color-well", c.well);
  root.setProperty("--color-hover", c.hover);
  root.setProperty("--color-active", c.active);
  root.setProperty("--color-icon-tile", c.iconTile);
  root.setProperty("--color-track", c.track);
  root.setProperty("--color-border", c.border);
  root.setProperty("--color-highlight", c.highlight);
  root.setProperty("--color-focus-ring", c.focusRing);
  root.setProperty("--color-on-accent", c.onAccent);
  root.setProperty("--color-text", c.text);
  root.setProperty("--color-text-muted", c.textMuted);
  root.setProperty("--color-danger", c.danger);
  root.setProperty("--color-notch-shadow", c.notchShadow);
  root.setProperty("--color-scrim", c.scrim);

  const a = tokens.accentStates;
  root.setProperty("--accent-idle", a.idle);
  root.setProperty("--accent-focus", a.focus);
  root.setProperty("--accent-charging", a.charging);
  root.setProperty("--accent-low", a.lowBattery);
  if (!document.documentElement.dataset.accentEngine) {
    root.setProperty("--color-accent", a.idle);
  }
  // Follows the *live* accent (substituted at :root, inherited below).
  root.setProperty("--accent-soft", "color-mix(in srgb, var(--color-accent) 14%, transparent)");

  root.setProperty("--radius-island", px(tokens.radius.island));
  root.setProperty("--radius-card", px(tokens.radius.card));
  root.setProperty("--radius-pill", px(tokens.radius.pill));

  const s = tokens.spacing;
  root.setProperty("--space-grid", px(s.grid));
  root.setProperty("--space-xs", px(s.xs));
  root.setProperty("--space-sm", px(s.sm));
  root.setProperty("--space-md", px(s.md));
  root.setProperty("--space-lg", px(s.lg));
  root.setProperty("--space-xl", px(s.xl));

  const t = tokens.typography;
  root.setProperty("--font-family", t.fontFamily);
  root.setProperty("--font-mono", t.fontMono);
  root.setProperty("--font-size-xs", px(t.sizeXs));
  root.setProperty("--font-size-sm", px(t.sizeSm));
  root.setProperty("--font-size-md", px(t.sizeMd));
  root.setProperty("--font-size-lg", px(t.sizeLg));
  root.setProperty("--font-size-xl", px(t.sizeXl));
  root.setProperty("--font-weight-regular", `${t.weightRegular}`);
  root.setProperty("--font-weight-medium", `${t.weightMedium}`);
  root.setProperty("--font-weight-bold", `${t.weightBold}`);

  const m = tokens.motion;
  root.setProperty("--accent-fade", `${m.accentFadeMs}ms`);
  root.setProperty("--press-ms", `${m.pressMs}ms`);
  root.setProperty("--press-scale", `${m.pressScale}`);
  root.setProperty("--tab-slide", px(m.tabSlidePx));
  root.setProperty("--odometer-ms", `${m.odometerMs}ms`);

  root.setProperty("--segment-gap", px(tokens.viz.segmentGap));

  if (extra?.notchOpacity !== undefined) root.setProperty("--notch-opacity", `${extra.notchOpacity}`);

  document.documentElement.dataset.finish = tokens.finish;
}

/** applyTokens(mergeSettings(s)) plus the settings-only extras. */
export function applySettings(s: Settings): void {
  applyTokens(mergeSettings(s), { notchOpacity: s.notchOpacity });
}
