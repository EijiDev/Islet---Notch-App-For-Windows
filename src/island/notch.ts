import { baseTokens } from "../lib/tokens";

// The island's silhouette: ONE closed path whose parameters interpolate
// between the collapsed notch and the expanded "pour".
//
//  collapsed                       expanded
//  ═╗        ╔═  <- screen edge    ═╗      ╔═
//   ╰╮      ╭╯   <- concave ears    ╰╮    ╭╯
//    │ notch│                        │neck│
//    ╰──────╯                   ╭────╯    ╰────╮  <- concave fillets
//                               │     body     │
//                               ╰──────────────╯
//
// The path always has the same commands (ears, neck sides, fillets, body
// corners); the collapsed notch is simply the case where the body is as
// wide as the neck, the fillets and body-top corners have zero radius, and
// the "neck" ends right under the ears. That's what lets it morph
// continuously in both directions with a single spring.

export interface ShapeParams {
  /** Neck width (the notch itself when collapsed), excluding ears. */
  nw: number;
  /** y where the neck meets the body. */
  top: number;
  /** Concave neck→body fillet radius. */
  f: number;
  /** Body width / height (height measured from `top`). */
  bw: number;
  bh: number;
  /** Body top-corner and bottom-corner radii. */
  rt: number;
  rb: number;
  /** Ear (top-edge fillet) radius. */
  e: number;
}

const S = baseTokens.shape;

export function collapsedParams(width: number, height: number): ShapeParams {
  const e = S.ear;
  const bh = Math.max(1, height - e);
  return {
    nw: width,
    top: e,
    f: 0,
    bw: width,
    bh,
    rt: 0,
    rb: Math.min(S.notchRadius, bh, width / 2),
    e,
  };
}

export function expandedParams(panel: { width: number; height: number }, radius: number): ShapeParams {
  return {
    nw: S.neckWidth,
    top: S.neckHeight,
    f: S.neckFillet,
    bw: panel.width,
    bh: panel.height,
    rt: radius,
    rb: radius,
    e: S.ear,
  };
}

const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

export function mix(a: ShapeParams, b: ShapeParams, t: number): ShapeParams {
  const p = Math.max(0, Math.min(1, t));
  const out = {} as ShapeParams;
  for (const k of Object.keys(a) as (keyof ShapeParams)[]) out[k] = lerp(a[k], b[k], p);
  return out;
}

/** Bounding box of the shape (ears included), anchored at the top. */
export function bbox(p: ShapeParams): { width: number; height: number } {
  return { width: Math.max(p.bw, p.nw + 2 * p.e), height: p.top + p.bh };
}

/** SVG / CSS path() for the shape, horizontally centered on `cx`. */
export function shapePath(p: ShapeParams, cx: number): string {
  const k = S.squircle;
  // Keep every radius geometrically valid at intermediate states.
  const e = Math.max(0, p.e);
  const bot = p.top + p.bh;
  const rb = Math.max(0, Math.min(p.rb, p.bh / 2, p.bw / 2));
  const rt = Math.max(0, Math.min(p.rt, p.bh - rb, p.bw / 2));
  const nw = Math.max(0, Math.min(p.nw, p.bw - 2 * rt));
  const f = Math.max(0, Math.min(p.f, p.top - e, (p.bw - 2 * rt - nw) / 2));

  const xl = cx - nw / 2; // neck left
  const xr = cx + nw / 2; // neck right
  const bl = cx - p.bw / 2; // body left
  const br = cx + p.bw / 2; // body right
  const top = p.top;

  const n = (v: number) => Math.round(v * 100) / 100;
  const pt = (x: number, y: number) => `${n(x)} ${n(y)}`;

  return [
    `M ${pt(xl - e, 0)}`,
    `L ${pt(xr + e, 0)}`,
    // right ear: concave, flares into the screen edge
    `C ${pt(xr + e - k * e, 0)} ${pt(xr, e - k * e)} ${pt(xr, e)}`,
    `L ${pt(xr, top - f)}`,
    // right neck→body fillet (concave)
    `C ${pt(xr, top - f + k * f)} ${pt(xr + f - k * f, top)} ${pt(xr + f, top)}`,
    `L ${pt(br - rt, top)}`,
    `C ${pt(br - rt + k * rt, top)} ${pt(br, top + rt - k * rt)} ${pt(br, top + rt)}`,
    `L ${pt(br, bot - rb)}`,
    `C ${pt(br, bot - rb + k * rb)} ${pt(br - rb + k * rb, bot)} ${pt(br - rb, bot)}`,
    `L ${pt(bl + rb, bot)}`,
    `C ${pt(bl + rb - k * rb, bot)} ${pt(bl, bot - rb + k * rb)} ${pt(bl, bot - rb)}`,
    `L ${pt(bl, top + rt)}`,
    `C ${pt(bl, top + rt - k * rt)} ${pt(bl + rt - k * rt, top)} ${pt(bl + rt, top)}`,
    `L ${pt(xl - f, top)}`,
    // left neck→body fillet (concave)
    `C ${pt(xl - f + k * f, top)} ${pt(xl, top - f + k * f)} ${pt(xl, top - f)}`,
    `L ${pt(xl, e)}`,
    // left ear (concave)
    `C ${pt(xl, e - k * e)} ${pt(xl - e + k * e, 0)} ${pt(xl - e, 0)}`,
    "Z",
  ].join(" ");
}
