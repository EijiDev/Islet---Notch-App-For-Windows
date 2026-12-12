<script lang="ts">
  import { tick } from "svelte";
  import { Spring } from "svelte/motion";
  import Icon from "../lib/Icon.svelte";
  import { TABS } from "./registry";
  import { dock, nav, GROUPS, shortcutFor, type TabId } from "./nav.svelte";

  // Icons only, neutral. The active tab sits on a 44 px neutral soft
  // rounded square (white icon) with a tiny accent dot under it; the pair
  // slides between icons on one spring (transform only). Names +
  // shortcuts appear as a tooltip after a 300 ms hover.
  const x = new Spring(0, { stiffness: 0.22, damping: 0.68 });

  let tabsEl: HTMLElement | undefined = $state();
  let placed = false;

  let groups = $derived(
    GROUPS.map((g) => ({ ...g, tabs: dock.value.filter((t) => g.tabs.includes(t)) })).filter(
      (g) => g.tabs.length > 0
    )
  );

  async function measure() {
    await tick();
    const el = tabsEl?.querySelector<HTMLElement>(`[data-tab="${nav.active}"]`);
    if (!el || nav.editingDock) return;
    const target = el.offsetLeft + (el.offsetWidth - 44) / 2;
    if (!placed) {
      placed = true;
      await x.set(target, { instant: true });
      return;
    }
    void x.set(target);
  }

  $effect(() => {
    void nav.active;
    void nav.editingDock;
    void dock.value.length;
    void measure();
  });

  // Positions shift when the dock's contents or the font metrics change.
  $effect(() => {
    void dock.value.length;
    void nav.editingDock;
    if (!tabsEl) return;
    const ro = new ResizeObserver(() => void measure());
    ro.observe(tabsEl);
    return () => ro.disconnect();
  });

  // Only show the indicator when the active tab actually has an icon here.
  let showIndicator = $derived(!nav.editingDock && dock.value.includes(nav.active));

  function tip(id: TabId) {
    const k = shortcutFor(id);
    return k ? `${TABS[id].title} · ${k}` : TABS[id].title;
  }
</script>

<nav class="dock">
  <div class="tabs" bind:this={tabsEl}>
    {#if showIndicator}
      <div class="indicator" style:transform={`translateX(${x.current}px)`} aria-hidden="true"><i class="pip"></i></div>
    {/if}

    {#each groups as g, gi (g.id)}
      {#if gi > 0}<span class="divider" aria-hidden="true"></span>{/if}
      {#each g.tabs as id (id)}
        {@const active = id === nav.active && !nav.editingDock}
        <button
          class="tab"
          class:active
          data-tab={id}
          onclick={() => nav.go(id as TabId)}
          aria-label={TABS[id as TabId].title}
          aria-current={active ? "page" : undefined}
        >
          <span class="ico"><Icon name={TABS[id as TabId].icon} size={22} stroke={1.7} /></span>
          <span class="tip" role="tooltip">{tip(id as TabId)}</span>
        </button>
      {/each}
    {/each}

    <span class="divider" aria-hidden="true"></span>
    <button
      class="tab add"
      class:on={nav.editingDock}
      onclick={() => (nav.editingDock = !nav.editingDock)}
      aria-label="Add or reorder widgets"
    >
      <span class="ico"><Icon name={nav.editingDock ? "check" : "plus"} size={22} stroke={2} /></span>
      <span class="tip" role="tooltip">{nav.editingDock ? "Done" : "Customize dock"}</span>
    </button>
  </div>
</nav>

<style>
  .dock {
    padding: 6px var(--space-lg) 10px;
    display: flex;
    justify-content: center;
  }

  /* ~56 px bar: 44 px targets + 6 px padding. */
  .tabs {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px;
    height: 56px;
    border-radius: 20px;
    background: var(--color-dock);
  }

  .indicator {
    position: absolute;
    top: 6px;
    left: 0;
    width: 44px;
    height: 44px;
    border-radius: 14px;
    background: var(--color-active);
    pointer-events: none;
    will-change: transform;
  }

  /* The accent touch: a tiny dot under the active icon. */
  .pip {
    position: absolute;
    left: 50%;
    bottom: 4px;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: var(--color-accent);
  }

  .divider {
    width: 1px;
    height: 22px;
    margin: 0 2px;
    background: var(--color-border);
    flex-shrink: 0;
  }

  .tab {
    position: relative;
    z-index: 1;
    /* 44 px targets; they only give way if the dock is completely full. */
    flex: 0 1 44px;
    min-width: 34px;
    height: 44px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: none;
    border-radius: 14px;
    background: transparent;
    color: var(--color-text-muted);
    padding: 0;
    cursor: pointer;
    transition: transform var(--press-ms) ease-out;
  }

  .ico {
    display: flex;
    transition:
      transform 140ms ease,
      color 140ms ease;
  }

  .tab:hover .ico {
    color: var(--color-text);
    transform: translateY(-1px);
  }

  .tab:active:not(:disabled) {
    transform: scale(0.94);
  }

  .tab.active,
  .tab.active:hover .ico {
    color: var(--color-text);
  }

  .tab.add {
    color: var(--color-accent);
  }

  .tab.add.on {
    background: var(--color-active);
  }

  /* Tooltip after a 300 ms hover: name + shortcut. */
  .tip {
    position: absolute;
    bottom: calc(100% + 10px);
    left: 50%;
    transform: translate(-50%, 3px);
    padding: 5px 9px;
    border-radius: 8px;
    background: var(--color-well);
    color: var(--color-text);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-medium);
    white-space: nowrap;
    opacity: 0;
    pointer-events: none;
    transition:
      opacity 120ms ease,
      transform 120ms ease;
  }

  .tab:hover .tip {
    opacity: 1;
    transform: translate(-50%, 0);
    transition-delay: 300ms;
  }

  @media (prefers-reduced-motion: reduce) {
    .ico,
    .tip {
      transition: none;
    }
  }
</style>
