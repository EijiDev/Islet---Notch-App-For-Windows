<script lang="ts">
  import { onMount, onDestroy, untrack } from "svelte";
  import { Spring } from "svelte/motion";
  import { listen } from "@tauri-apps/api/event";
  import { Menu, MenuItem, CheckMenuItem, Submenu, PredefinedMenuItem } from "@tauri-apps/api/menu";
  import NotchPill from "./NotchPill.svelte";
  import Panel from "./Panel.svelte";
  import Banner from "./Banner.svelte";
  import ActivityHost from "./activities/ActivityHost.svelte";
  import { banner } from "./data/banner.svelte";
  import { activities, ACTIVITY_SIZE } from "./data/activities.svelte";
  import { media } from "./data/media.svelte";
  import { weather } from "./data/weather.svelte";
  import { focus, pause } from "./data/focus.svelte";
  import "./data/accent.svelte"; // living accent engine (side effect)
  import { nav } from "./nav.svelte";
  import { bbox, collapsedParams, expandedParams, mix, shapePath } from "./notch";
  import { activityConfig } from "../lib/activityConfig.svelte";
  import { applySettings, applyTokens, type Settings } from "../lib/theme";
  import {
    getSettings,
    setSettings,
    onSettingsChanged,
    updateHitBounds,
    resizeIsland,
    openSettingsWindow,
    mediaControl,
    volumeStep,
    quitApp,
    islandMemory,
  } from "../lib/ipc";
  import { baseTokens, THEMES, THEME_ORDER, type ThemeId } from "../lib/tokens";

  const S = baseTokens.shape;
  const NOTCH_H = S.notchHeight;
  const SPLIT_GAP = 26;
  const SPLIT_PAD = 16;
  /** Idle is compact; a live activity (timer, media, charging…) gets more room. */
  const MIN_NOTCH_W = 112;
  const MIN_LIVE_W = 184;
  const BANNER = { width: 460, height: 44 };
  /** Panel body; the neck above it is added by the shape. */
  const PANEL = { width: 760, height: 360 };

  let expanded = $state(false);
  let islandRadius = $state(baseTokens.radius.island);
  let settings = $state<Settings | null>(null);

  // --- what the closed notch shows ------------------------------------------------
  // Priority: Message banner > live activity > now playing > idle.
  let sideWidth = $state(0);
  let live = $state(false);
  let hovered = $state(false);

  let compact = $derived.by(() => {
    if (banner.current) return { mode: "banner" as const, ...BANNER };
    if (activities.current) {
      return { mode: "activity" as const, ...ACTIVITY_SIZE[activities.current.activity.kind] };
    }
    const mode = activityConfig.value.media && media.playing ? ("media" as const) : ("pill" as const);
    // Adaptive width: symmetric around the center gap, sized to content.
    let width = Math.max(live ? MIN_LIVE_W : MIN_NOTCH_W, 2 * sideWidth + SPLIT_GAP + 2 * SPLIT_PAD);
    return { mode, width, height: NOTCH_H };
  });

  // --- the shape --------------------------------------------------------------------
  // Three springs: notch width/height (adaptive size, slight overshoot) and
  // morph progress (notch ⇄ pour). The silhouette is one clip-path built
  // from them; content only fades/translates.
  const cw = new Spring(MIN_NOTCH_W, { stiffness: 0.2, damping: 0.62 });
  const ch = new Spring(NOTCH_H, { stiffness: 0.2, damping: 0.62 });
  const progress = new Spring(0, baseTokens.motion.morph);
  const introY = new Spring(0, { stiffness: 0.12, damping: 0.6 });

  let innerWidth = $state(0);
  let innerHeight = $state(0);
  let expandedShape = $derived(expandedParams(PANEL, islandRadius));
  let params = $derived(mix(collapsedParams(cw.current, ch.current), expandedShape, progress.current));
  let box = $derived(bbox(params));
  let cx = $derived(innerWidth / 2);
  let d = $derived(shapePath(params, cx));
  let compactOpacity = $derived(Math.max(0, 1 - progress.current * 2.5));
  let panelOpacity = $derived(Math.max(0, Math.min(1, (progress.current - 0.35) / 0.5)));

  // --- window footprint ---------------------------------------------------------------
  // The window is the shape's bounding box plus room for the soft shadow.
  // Growing happens *before* an animation (to the union of where the shape
  // is and where it's going), shrinking only after it settles, so the
  // shape is never clipped and transparent window area stays minimal
  // (it would otherwise eat clicks meant for apps at the top of the screen).
  const winFor = (b: { width: number; height: number }) => ({
    width: Math.ceil(b.width + 2 * S.shadowX),
    height: Math.ceil(b.height + S.shadowBottom),
  });

  let win = { width: 0, height: 0 };
  async function sizeWindow(b: { width: number; height: number }) {
    const w = winFor(b);
    if (w.width !== win.width || w.height !== win.height) {
      win = w;
      await resizeIsland(w.width, w.height);
    }
    await updateHitBounds({ x: (w.width - b.width) / 2, y: 0, width: b.width, height: b.height });
  }

  let gen = 0;
  async function animateTo(w: number, h: number, p: number) {
    const g = ++gen;
    const target = bbox(mix(collapsedParams(w, h), expandedShape, p));
    const now = untrack(() => box);
    await sizeWindow({
      width: Math.max(target.width, now.width),
      height: Math.max(target.height, now.height),
    });
    await Promise.all([cw.set(w), ch.set(h), progress.set(p)]);
    if (g === gen) await sizeWindow(target);
  }

  $effect(() => {
    const w = compact.width;
    const h = compact.height;
    const p = expanded ? 1 : 0;
    untrack(() => void animateTo(w, h, p));
  });

  // --- memory: trim while collapsed -------------------------------------------------------
  // The collapsed notch is tiny and rarely repaints, so WebView2 is told to
  // keep a low memory target (it drops caches it can rebuild). Normal
  // again the moment the panel opens; low again 3 s after it closes, so a
  // quick close-reopen doesn't pay to rebuild them.
  $effect(() => {
    if (expanded) {
      void islandMemory(false);
      return;
    }
    const t = setTimeout(() => void islandMemory(true), 3000);
    return () => clearTimeout(t);
  });

  // --- expand / collapse -----------------------------------------------------------------
  let hoverOpened = false;
  let interacted = false;

  function setExpanded(next: boolean, viaHover = false) {
    if (expanded === next) return;
    // Opening the panel wins over a banner in flight.
    if (next && banner.current) banner.dismiss();
    hoverOpened = next && viaHover;
    interacted = false;
    expanded = next;
  }

  // Flashing a banner from the Message tab closes the panel first.
  $effect(() => {
    void banner.serial;
    if (untrack(() => banner.current && expanded)) setExpanded(false);
  });

  // --- hover: open after a short dwell ------------------------------------------------
  // One step, straight to the panel (no intermediate "peek" state that
  // grew the notch first and then morphed again). The dwell only filters
  // out a cursor passing over the top edge on its way somewhere else.
  const HOVER_OPEN_MS = 200;
  let openTimer: ReturnType<typeof setTimeout> | undefined;
  let leaveTimer: ReturnType<typeof setTimeout> | undefined;
  const hoverable = () => compact.mode === "pill" || compact.mode === "media";

  function onEnter() {
    hovered = true;
    clearTimeout(leaveTimer);
    if (expanded || !hoverable()) return;
    openTimer = setTimeout(() => setExpanded(true, true), HOVER_OPEN_MS);
  }

  function onLeave() {
    hovered = false;
    clearTimeout(openTimer);
    // A panel that only opened from hovering closes again when the
    // pointer leaves without having been used.
    if (expanded && hoverOpened && !interacted) {
      leaveTimer = setTimeout(() => setExpanded(false), 450);
    }
  }

  // --- gestures ------------------------------------------------------------------------------
  let wheelAcc = 0;
  let lastStep = 0;
  function onWheel(e: WheelEvent) {
    if (expanded) return;
    wheelAcc += e.deltaY;
    const now = performance.now();
    // One 2% step per half wheel notch; trackpads deliver many small deltas.
    while (Math.abs(wheelAcc) >= 50 && now - lastStep > 30) {
      const up = wheelAcc < 0;
      wheelAcc += up ? 50 : -50;
      lastStep = now;
      void volumeStep(up);
    }
  }

  function onPointerDown(e: PointerEvent) {
    interacted = true;
    if (e.button === 1) e.preventDefault(); // no autoscroll cursor
  }

  function onAuxClick(e: MouseEvent) {
    if (e.button === 1 && !expanded) void mediaControl("toggle");
  }

  async function setTheme(id: ThemeId) {
    const s = await getSettings();
    await setSettings({ ...s, theme: id, accent: THEMES[id].accent });
  }

  function runningCountdowns() {
    const f = focus.value;
    return [f.pomodoro.timer, ...f.timers].filter((c) => c.endsAt !== null);
  }

  async function onContextMenu(e: MouseEvent) {
    e.preventDefault();
    const current = settings?.theme ?? "graphite";
    const running = runningCountdowns();
    const themeItems = await Promise.all(
      THEME_ORDER.map((id) =>
        CheckMenuItem.new({ text: THEMES[id].name, checked: id === current, action: () => void setTheme(id) })
      )
    );
    const menu = await Menu.new({
      items: [
        await Submenu.new({ text: "Theme", items: themeItems }),
        await MenuItem.new({
          text: running.length ? "Pause timer" : "No timer running",
          enabled: running.length > 0,
          action: () => running.forEach((c) => pause(c)),
        }),
        await PredefinedMenuItem.new({ item: "Separator" }),
        await MenuItem.new({ text: "Settings…", action: () => void openSettingsWindow() }),
        await MenuItem.new({ text: "Quit", action: () => void quitApp() }),
      ],
    });
    await menu.popup();
  }

  // --- idle dim: after 5 s untouched, fade to the user's notch opacity ------------------------
  let dimmed = $state(false);
  $effect(() => {
    const eligible = !expanded && !hovered && hoverable();
    dimmed = false;
    if (!eligible) return;
    const t = setTimeout(() => (dimmed = true), 5000);
    return () => clearTimeout(t);
  });

  // --- keyboard ----------------------------------------------------------------------------------
  // Alt+1…Alt+0 switch dock tabs while the panel has focus. Window-local
  // on purpose: global Alt+digit hotkeys would steal them from every app.
  function onKey(e: KeyboardEvent) {
    if (!expanded) return;
    if (e.key === "Escape") {
      setExpanded(false);
      return;
    }
    if (e.altKey && !e.ctrlKey && /^Digit[0-9]$/.test(e.code)) {
      if (nav.goToShortcut(Number(e.code.slice(5)))) e.preventDefault();
    }
  }

  async function toggleTheme() {
    const current = await getSettings();
    const next = current.finish === "glass" ? "solid" : "glass";
    await setSettings({ ...current, finish: next });
  }

  let unlisten: (() => void)[] = [];

  onMount(async () => {
    applyTokens(baseTokens);
    const s = await getSettings();
    settings = s;
    applySettings(s);
    islandRadius = s.radiusIsland;

    unlisten.push(
      await onSettingsChanged((next) => {
        settings = next;
        applySettings(next);
        islandRadius = next.radiusIsland;
      })
    );
    unlisten.push(await listen("island:toggle-hotkey", () => setExpanded(!expanded)));
    // First run: drop in from the top edge once onboarding finishes.
    unlisten.push(
      await listen("island:intro", () => {
        void introY.set(-(NOTCH_H + 24), { instant: true }).then(() => introY.set(0));
      })
    );
    // Hidden behind a fullscreen app: don't come back expanded.
    unlisten.push(
      await listen<boolean>("island:fullscreen", (e) => {
        if (e.payload) setExpanded(false);
      })
    );

    // Show cached weather immediately and refresh it if stale.
    void weather.refresh();
  });

  onDestroy(() => {
    clearTimeout(openTimer);
    clearTimeout(leaveTimer);
    unlisten.forEach((f) => f());
  });
</script>

<svelte:window bind:innerWidth bind:innerHeight onkeydown={onKey} />

<div
  class="stage"
  class:dimmed
  style:transform={introY.current !== 0 ? `translateY(${introY.current}px)` : undefined}
>
  <!-- Soft shadow lives on the parent so it follows the clipped shape. -->
  <div class="notch">
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="shape"
      style:clip-path={`path('${d}')`}
      onpointerenter={onEnter}
      onpointerleave={onLeave}
      onwheel={onWheel}
      onpointerdown={onPointerDown}
      onauxclick={onAuxClick}
      oncontextmenu={onContextMenu}
    >
      <div
        class="surface fill"
        data-finish={compact.mode === "banner" && banner.current && progress.current < 0.5 ? banner.current.finish : undefined}
      ></div>

      {#if progress.current < 0.4}
        <div
          class="compact"
          style:left={`${cx - compact.width / 2}px`}
          style:width={`${compact.width}px`}
          style:height={`${compact.height}px`}
          style:opacity={compactOpacity}
        >
          {#if compact.mode === "banner" && banner.current}
            {#key banner.serial}
              <Banner spec={banner.current} onDismiss={() => banner.dismiss()} />
            {/key}
          {:else if compact.mode === "activity" && activities.current}
            {#key activities.current.id}
              <ActivityHost activity={activities.current.activity} onOpenPanel={() => setExpanded(true)} />
            {/key}
          {:else}
            <button class="open" aria-label="Open island" onclick={() => setExpanded(true)}>
              <NotchPill mediaMode={compact.mode === "media"} bind:sideWidth bind:live />
            </button>
          {/if}
        </div>
      {/if}

      {#if progress.current > 0.3}
        <div
          class="content"
          style:left={`${cx - PANEL.width / 2}px`}
          style:top={`${S.neckHeight}px`}
          style:transform={progress.current < 0.999 ? `translateY(${params.top - S.neckHeight}px)` : undefined}
          style:opacity={panelOpacity}
        >
          <Panel
            onToggleTheme={toggleTheme}
            onOpenSettings={() => void openSettingsWindow()}
            onClose={() => setExpanded(false)}
          />
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .stage {
    position: relative;
    width: 100%;
    height: 100%;
    transition: opacity 600ms ease;
  }

  .stage.dimmed {
    opacity: var(--notch-opacity, 0.85);
  }

  .notch {
    position: absolute;
    inset: 0;
    /* Separates the notch from the desktop (not an in-app surface
       shadow). Under the notch only: the top is flush with the screen
       edge, so a downward offset keeps it off the edge itself. */
    filter: drop-shadow(0 4px 9px var(--color-notch-shadow));
  }

  .shape {
    position: absolute;
    inset: 0;
  }

  .fill {
    position: absolute;
    inset: 0;
  }

  .compact {
    position: absolute;
    top: 0;
    display: flex;
    justify-content: center;
  }

  .open {
    width: 100%;
    height: 100%;
    padding: 0;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .open:active {
    transform: none;
  }

  /* Content rests at its final position with no transform, so the
     accessibility tree's bounds match the screen; only the morph moves it. */
  .content {
    position: absolute;
  }
</style>
