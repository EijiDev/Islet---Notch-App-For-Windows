<script lang="ts">
  import { tick } from "svelte";
  import { flip } from "svelte/animate";
  import Icon from "../lib/Icon.svelte";
  import { TABS } from "./registry";
  import { ALL_TABS, dock, type TabId } from "./nav.svelte";

  // Pointer-event reordering rather than HTML5 drag-and-drop: Tauri's
  // native file-drop handler (needed by the Files shelf to receive real
  // paths) owns the window's IDropTarget, which disables HTML5 DnD inside
  // the webview on Windows. Pointer events also let the dragged chip
  // follow the cursor via `transform` only, staying on the compositor.

  let available = $derived(ALL_TABS.filter((t) => !dock.value.includes(t)));

  let dragging = $state<TabId | null>(null);
  let offset = $state({ x: 0, y: 0 });
  let grab = { dx: 0, dy: 0 };
  let row: HTMLElement | undefined = $state();

  const itemEl = (id: TabId) => row?.querySelector<HTMLElement>(`[data-id="${id}"]`) ?? null;

  function down(e: PointerEvent, id: TabId) {
    if (e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const r = itemEl(id)!.getBoundingClientRect();
    grab = { dx: e.clientX - r.left, dy: e.clientY - r.top };
    offset = { x: 0, y: 0 };
    dragging = id;
  }

  async function move(e: PointerEvent) {
    if (!dragging || !row) return;
    const id = dragging;

    // The chips wrap onto several lines, so hit-test in 2D: whichever
    // chip the cursor is over takes our slot.
    const target = [...row.querySelectorAll<HTMLElement>("[data-id]")].find((el) => {
      if (el.dataset.id === id) return false;
      const r = el.getBoundingClientRect();
      return e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
    });
    if (target) {
      const next = dock.value.filter((t) => t !== id);
      next.splice(dock.value.indexOf(target.dataset.id as TabId), 0, id);
      dock.value = next;
      await tick();
    }

    // Keep the chip under the cursor relative to its (possibly new) slot:
    // natural position = rendered position minus the current transform.
    const el = itemEl(id);
    if (!el || dragging !== id) return;
    const r = el.getBoundingClientRect();
    offset = {
      x: e.clientX - grab.dx - (r.left - offset.x),
      y: e.clientY - grab.dy - (r.top - offset.y),
    };
  }

  function up() {
    dragging = null;
    offset = { x: 0, y: 0 };
  }

  function remove(id: TabId) {
    if (dock.value.length <= 1) return;
    dock.value = dock.value.filter((t) => t !== id);
  }

  function add(id: TabId) {
    dock.value = [...dock.value, id];
  }
</script>

<div class="editor">
  <div class="section">
    <span class="label">In dock · drag to reorder</span>
    <div class="row" bind:this={row}>
      {#each dock.value as id (id)}
        <div
          class="item"
          class:dragging={dragging === id}
          data-id={id}
          style:transform={dragging === id ? `translate(${offset.x}px, ${offset.y}px)` : undefined}
          animate:flip={{ duration: dragging === id ? 0 : 180 }}
        >
          <button
            class="chip grab"
            onpointerdown={(e) => down(e, id)}
            onpointermove={move}
            onpointerup={up}
            onpointercancel={up}
          >
            <Icon name="grip" size={12} />
            <Icon name={TABS[id].icon} size={14} />
            {TABS[id].title}
          </button>
          {#if dock.value.length > 1}
            <button class="rm" onclick={() => remove(id)} aria-label={`Remove ${TABS[id].title}`}>
              <Icon name="x" size={9} />
            </button>
          {/if}
        </div>
      {/each}
    </div>
  </div>

  <div class="section">
    <span class="label">Add widgets</span>
    <div class="row">
      {#each available as id (id)}
        <button class="chip" onclick={() => add(id)}>
          <Icon name="plus" size={11} />
          <Icon name={TABS[id].icon} size={14} />
          {TABS[id].title}
        </button>
      {:else}
        <span class="muted all">Every widget is already in the dock.</span>
      {/each}
    </div>
  </div>
</div>

<style>
  .editor {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    padding-top: var(--space-xs);
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .item {
    position: relative;
  }

  .item.dragging {
    z-index: 2;
  }

  .chip {
    height: 30px;
    font-size: var(--font-size-sm);
  }

  .grab {
    cursor: grab;
    touch-action: none;
    user-select: none;
  }

  .dragging .grab {
    cursor: grabbing;
    border-color: var(--color-text-muted);
    background: var(--color-hover);
  }

  .grab :global(svg:first-child) {
    color: var(--color-text-muted);
  }

  .rm {
    position: absolute;
    top: -5px;
    right: -5px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    border: none;
    padding: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color-border);
    color: var(--color-text);
    cursor: pointer;
    opacity: 0;
  }

  .item:hover .rm {
    opacity: 1;
  }

  .all {
    font-size: var(--font-size-sm);
  }
</style>
