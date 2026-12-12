<script lang="ts" module>
  import { Persisted } from "../../lib/persisted.svelte";

  export const shelf = new Persisted<string[]>("files.shelf", []);
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import Icon from "../../lib/Icon.svelte";
  import { openPath, revealPath, startFileDrag } from "../../lib/ipc";

  let hovering = $state(false);
  let error = $state<string | null>(null);

  // OS file drops arrive through Tauri's native drag-drop handler (it owns
  // the IDropTarget, so HTML5 `drop` events never see real file paths).
  onMount(() => {
    const un = getCurrentWebview().onDragDropEvent((event) => {
      const p = event.payload;
      if (p.type === "enter" || p.type === "over") hovering = true;
      else if (p.type === "leave") hovering = false;
      else if (p.type === "drop") {
        hovering = false;
        const next = shelf.value.slice();
        for (const path of p.paths) if (!next.includes(path)) next.push(path);
        shelf.value = next;
      }
    });
    return () => void un.then((f) => f());
  });

  const nameOf = (path: string) => path.split(/[\\/]/).pop() || path;
  const extOf = (path: string) => {
    const n = nameOf(path);
    const i = n.lastIndexOf(".");
    return i > 0 ? n.slice(i + 1, i + 5).toUpperCase() : "";
  };

  // Drag-out: start the native OLE drag once the pointer has moved a few
  // px, so a plain click/double-click doesn't begin a drag.
  let pressed: { path: string[]; x: number; y: number } | null = null;

  function down(e: PointerEvent, paths: string[]) {
    if (e.button !== 0) return;
    pressed = { path: paths, x: e.clientX, y: e.clientY };
  }

  function move(e: PointerEvent) {
    if (!pressed) return;
    if (Math.hypot(e.clientX - pressed.x, e.clientY - pressed.y) > 4) {
      const paths = pressed.path;
      pressed = null;
      startFileDrag(paths).catch((err) => (error = String(err)));
    }
  }

  function remove(path: string) {
    shelf.value = shelf.value.filter((p) => p !== path);
  }

  async function open(path: string) {
    error = null;
    await openPath(path).catch((err) => (error = String(err)));
  }
</script>

<svelte:window onpointermove={move} onpointerup={() => (pressed = null)} />

<div class="w" class:hovering>
  {#if shelf.value.length === 0}
    <div class="empty drop">
      <Icon name="folder" size={16} />
      Drop files here, drag them out into any app <span class="kbd">Drag</span>
    </div>
  {:else}
    <div class="bar">
      <span class="muted">{shelf.value.length} item{shelf.value.length === 1 ? "" : "s"} · drag out to use · double-click to open</span>
      <span class="spacer"></span>
      {#if error}<span class="err">{error}</span>{/if}
      <button class="btn small" onpointerdown={(e) => down(e, shelf.value)}>Drag all</button>
      <button class="btn small ghost" onclick={() => (shelf.value = [])}>Clear</button>
    </div>
    <ul class="grid scroll">
      {#each shelf.value as path (path)}
        <li class="item" title={path}>
          <button
            class="tile"
            onpointerdown={(e) => down(e, [path])}
            ondblclick={() => open(path)}
          >
            <span class="icon"><Icon name="file" size={26} stroke={1.4} /><b>{extOf(path)}</b></span>
            <span class="name">{nameOf(path)}</span>
          </button>
          <div class="actions">
            <button class="btn small icon ghost" onclick={() => revealPath(path)} aria-label="Show in folder"><Icon name="folder" size={12} /></button>
            <button class="btn small icon ghost" onclick={() => remove(path)} aria-label="Remove from shelf"><Icon name="x" size={12} /></button>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .w {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    border-radius: var(--radius-card);
    outline: 1.5px dashed transparent;
    outline-offset: -1px;
  }

  .w.hovering {
    outline-color: var(--color-text-muted);
    background: var(--color-card);
  }

  .drop {
    background: var(--color-well);
    outline: 1.5px dashed var(--color-track);
    outline-offset: -8px;
    border-radius: var(--radius-card);
  }

  .bar {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: var(--font-size-xs);
  }

  .spacer {
    flex: 1;
  }

  .err {
    color: var(--color-danger);
  }

  .grid {
    list-style: none;
    margin: 0;
    padding: 0;
    flex: 1;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    grid-auto-rows: max-content;
    gap: var(--space-grid);
  }

  .item {
    position: relative;
  }

  .tile {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 12px 6px 8px;
    border: none;
    border-radius: 14px;
    background: var(--color-card);
    color: inherit;
    font: inherit;
    cursor: grab;
  }

  .tile:hover {
    border-color: var(--color-text-muted);
  }

  .icon {
    position: relative;
    color: var(--color-text-muted);
  }

  .icon b {
    position: absolute;
    left: 50%;
    bottom: 3px;
    transform: translateX(-50%);
    font-size: 7px;
    color: var(--color-text);
  }

  .name {
    font-size: var(--font-size-xs);
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .actions {
    position: absolute;
    top: 2px;
    right: 2px;
    display: flex;
    opacity: 0;
  }

  .item:hover .actions {
    opacity: 1;
  }
</style>
