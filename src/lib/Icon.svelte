<script lang="ts" module>
  // 24x24 stroke icons, drawn for this project. Kept as raw path data
  // (not an icon font / package) so every icon is a few hundred bytes of
  // inline SVG that inherits `currentColor` and needs no network or build
  // plugin.
  export const ICONS = {
    home: "M3 10.5 12 3l9 7.5M5 9v11h5v-6h4v6h5V9",
    cpu: "M9 3v3M15 3v3M9 18v3M15 18v3M3 9h3M3 15h3M18 9h3M18 15h3M6 6h12v12H6zM9.5 9.5h5v5h-5z",
    clipboard: "M9 4h6v3H9zM9 5.5H6.5A1.5 1.5 0 0 0 5 7v12.5A1.5 1.5 0 0 0 6.5 21h11a1.5 1.5 0 0 0 1.5-1.5V7a1.5 1.5 0 0 0-1.5-1.5H15",
    note: "M5 3.5h10l4 4V20.5H5zM15 3.5V7.5h4M8 12h8M8 16h5",
    timer: "M10 2.5h4M12 7v6l3 2M12 21a8 8 0 1 0 0-16 8 8 0 0 0 0 16z",
    folder: "M3 6.5A1.5 1.5 0 0 1 4.5 5H9l2 2.5h8.5A1.5 1.5 0 0 1 21 9v9.5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5z",
    battery: "M3 8h15v8H3zM21 10.5v3M6 11v2M9 11v2",
    cloud: "M7 18.5h10a4 4 0 0 0 .6-7.95A6 6 0 0 0 6.1 11 3.75 3.75 0 0 0 7 18.5z",
    sun: "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4",
    rain: "M7 14.5h10a4 4 0 0 0 .6-7.95A6 6 0 0 0 6.1 7 3.75 3.75 0 0 0 7 14.5zM8 18l-1 3M12 18l-1 3M16 18l-1 3",
    snow: "M7 13.5h10a4 4 0 0 0 .6-7.95A6 6 0 0 0 6.1 6 3.75 3.75 0 0 0 7 13.5zM8 17.5h.01M12 17.5h.01M16 17.5h.01M10 20.5h.01M14 20.5h.01",
    storm: "M7 14.5h10a4 4 0 0 0 .6-7.95A6 6 0 0 0 6.1 7 3.75 3.75 0 0 0 7 14.5zM12.5 15l-2 3.5h3l-2 3.5",
    fog: "M7 12h10a4 4 0 0 0 .6-7.95A6 6 0 0 0 6.1 4.5 3.75 3.75 0 0 0 7 12zM4 16h16M6 19.5h12",
    globe: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c2.5 2.5 3.5 5.5 3.5 9s-1 6.5-3.5 9c-2.5-2.5-3.5-5.5-3.5-9s1-6.5 3.5-9z",
    ruler: "M3 16.5 16.5 3 21 7.5 7.5 21zM7.5 12.5l1.5 1.5M10 10l2 2M12.5 7.5l1.5 1.5M15 5l2 2",
    pipette: "M14.5 4.5a2.1 2.1 0 0 1 3 0l2 2a2.1 2.1 0 0 1 0 3L17 12l-5-5zM12 7l-8 8v4h4l8-8",
    link: "M10 14a4 4 0 0 0 5.66 0l3-3a4 4 0 0 0-5.66-5.66l-1 1M14 10a4 4 0 0 0-5.66 0l-3 3a4 4 0 0 0 5.66 5.66l1-1",
    message: "M4 5h16v11H9l-5 4z",
    chart: "M4 20V10M10 20V4M16 20v-7M22 20H2",
    plus: "M12 5v14M5 12h14",
    x: "M6 6l12 12M18 6 6 18",
    pin: "M9 3h6l-1 6 3 3v2H7v-2l3-3zM12 14v7",
    search: "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM21 21l-5-5",
    trash: "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13",
    copy: "M9 9h11v11H9zM5 15H4V4h11v1",
    play: "M7 4.5v15l12-7.5z",
    pause: "M7 4h3.5v16H7zM13.5 4H17v16h-3.5z",
    reset: "M4 12a8 8 0 1 0 2.35-5.65M4 4v4.5h4.5",
    grip: "M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01",
    check: "M5 12.5l4.5 4.5L19 7.5",
    external: "M14 4h6v6M20 4l-9 9M18 14v6H4V6h6",
    flag: "M5 21V4M5 4h11l-2 4 2 4H5",
    moon: "M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z",
    settings: "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z",
    contrast: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 3v18",
    file: "M6 3h8l4 4v14H6zM14 3v4h4",
    bolt: "M13 2 4 14h7l-1 8 9-12h-7z",
    volume: "M4 9.5h3.5L12 5v14l-4.5-4.5H4zM16 9a4 4 0 0 1 0 6M18.5 6.5a7.5 7.5 0 0 1 0 11",
    mute: "M4 9.5h3.5L12 5v14l-4.5-4.5H4zM16.5 9.5l5 5M21.5 9.5l-5 5",
    prev: "M18 5v14L8 12zM6 5v14",
    next: "M6 5v14l10-7zM18 5v14",
    shuffle: "M3 7h3.5c2 0 3.2.9 4.3 2.6l2.4 4.8c1.1 1.7 2.3 2.6 4.3 2.6H21M3 17h3.5c1.5 0 2.5-.5 3.4-1.5M13.6 8.5C14.5 7.5 15.5 7 17 7h4M18 4l3 3-3 3M18 14l3 3-3 3",
    repeat: "M17 2.5l3 3-3 3M4 11.5v-2a4 4 0 0 1 4-4h12M7 21.5l-3-3 3-3M20 12.5v2a4 4 0 0 1-4 4H4",
    bell: "M6 16V11a6 6 0 1 1 12 0v5l1.5 2h-15zM10 20.5a2 2 0 0 0 4 0",
    music: "M9 18V6l11-2v12M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
    lyrics: "M3 6h11M3 10h11M3 14h7M18 17.5V5l3-1M18 17.5a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z",
    plug: "M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4",
  } as const;

  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  let {
    name,
    size = 16,
    stroke = 1.8,
  }: { name: IconName; size?: number; stroke?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={ICONS[name]} />
</svg>
