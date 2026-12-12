<script lang="ts">
  import Header from "./Header.svelte";
  import Dock from "./Dock.svelte";
  import DockEditor from "./DockEditor.svelte";
  import { TABS } from "./registry";
  import { nav } from "./nav.svelte";

  let {
    onToggleTheme,
    onOpenSettings,
    onClose,
  }: {
    onToggleTheme: () => void;
    onOpenSettings: () => void;
    onClose: () => void;
  } = $props();

  let tab = $derived(TABS[nav.active]);
  let Body = $derived(tab.component);

</script>

<!-- The panel's background and silhouette are drawn by Island.svelte's
     "pour" shape; this component only lays out content on top of it. -->
<div class="panel">
  <Header
    icon={nav.editingDock ? "plus" : tab.icon}
    title={nav.editingDock ? "Customize dock" : tab.title}
    subtitle={nav.editingDock ? "Add, remove and reorder widgets" : tab.subtitle}
    {onToggleTheme}
    {onOpenSettings}
    {onClose}
  />
  <div class="body">
    {#if nav.editingDock}
      <DockEditor />
    {:else}
      {#key nav.active}
        <div class="view" style:--dir={nav.direction}>
          <Body />
        </div>
      {/key}
    {/if}
  </div>
  <Dock />
</div>

<style>
  .panel {
    position: relative;
    width: 760px;
    height: 360px;
    display: flex;
    flex-direction: column;
  }

  .body {
    position: relative;
    flex: 1;
    min-height: 0;
    padding: 0 var(--space-lg);
  }

  /* Tab switch slides in the direction of travel (by dock index):
     6px + fade, transform/opacity only. */
  .view {
    height: 100%;
    animation: enter 240ms cubic-bezier(0.22, 1, 0.36, 1);
  }

  @keyframes enter {
    from {
      opacity: 0;
      transform: translateX(calc(var(--dir, 1) * var(--tab-slide)));
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .view {
      animation: none;
    }
  }
</style>
