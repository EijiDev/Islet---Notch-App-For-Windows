<script lang="ts">
  import Icon from "../../lib/Icon.svelte";
  import { clipboard } from "../data/clipboard.svelte";
  import { clipboardCopy, clipboardPin, clipboardDelete, clipboardClear } from "../../lib/ipc";
  import { timeAgo } from "../../lib/format";

  type Filter = "all" | "text" | "image" | "pinned";
  let query = $state("");
  let filter = $state<Filter>("all");
  let copiedId = $state<number | null>(null);

  let shown = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return clipboard.entries
      .filter((e) => {
        if (filter === "pinned" && !e.pinned) return false;
        if (filter === "text" && e.kind !== "text") return false;
        if (filter === "image" && e.kind !== "image") return false;
        if (q && !(e.text ?? "").toLowerCase().includes(q)) return false;
        return true;
      })
      // Pinned first, then most recent.
      .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.ts - a.ts);
  });

  async function copy(id: number) {
    await clipboardCopy(id);
    copiedId = id;
    setTimeout(() => {
      if (copiedId === id) copiedId = null;
    }, 1200);
  }
</script>

<div class="w">
  <div class="toolbar">
    <div class="search">
      <Icon name="search" size={14} />
      <input class="input" placeholder="Search clipboard" bind:value={query} />
    </div>
    {#each [["all", "All"], ["text", "Text"], ["image", "Images"], ["pinned", "Pinned"]] as [id, label] (id)}
      <button class="chip" class:on={filter === id} onclick={() => (filter = id as Filter)}>{label}</button>
    {/each}
    <button class="btn small ghost" onclick={() => clipboardClear()} title="Clear everything except pinned">
      Clear
    </button>
  </div>

  {#if shown.length === 0}
    <div class="empty">
      <Icon name="clipboard" size={16} />
      {#if clipboard.entries.length === 0}
        Copy anything and it lands here <span class="kbd">Ctrl+C</span>
      {:else}
        Nothing matches that search <span class="kbd">Esc</span>
      {/if}
    </div>
  {:else}
    <ul class="list scroll">
      {#each shown as e (e.id)}
        <li class="row" class:pinned={e.pinned}>
          <button class="content" onclick={() => copy(e.id)} title="Copy again">
            {#if e.kind === "image"}
              <img src={e.thumb} alt="" />
              <span class="muted num">{e.width}×{e.height}</span>
            {:else}
              <span class="text">{e.text}</span>
            {/if}
          </button>
          <span class="meta muted">{copiedId === e.id ? "Copied" : timeAgo(e.ts)}</span>
          <div class="actions">
            <button
              class="btn small icon ghost"
              class:active={e.pinned}
              onclick={() => clipboardPin(e.id, !e.pinned)}
              aria-label={e.pinned ? "Unpin" : "Pin"}
            >
              <Icon name="pin" size={13} />
            </button>
            <button class="btn small icon ghost" onclick={() => clipboardDelete(e.id)} aria-label="Delete">
              <Icon name="trash" size={13} />
            </button>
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
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .search {
    flex: 1;
    position: relative;
    display: flex;
    align-items: center;
    color: var(--color-text-muted);
  }

  .search :global(svg) {
    position: absolute;
    left: 10px;
  }

  .search .input {
    width: 100%;
    padding-left: 30px;
  }

  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    padding: 4px 4px 4px 10px;
    border-radius: 12px;
    background: var(--color-well);
  }

  .row.pinned {
    box-shadow: inset 2px 0 0 var(--color-text-muted);
  }

  .content {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    padding: 4px 0;
  }

  .text {
    font-size: var(--font-size-sm);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  img {
    height: 36px;
    max-width: 120px;
    border-radius: 6px;
    object-fit: cover;
  }

  .meta {
    font-size: var(--font-size-xs);
    flex-shrink: 0;
  }

  .actions {
    display: flex;
    flex-shrink: 0;
  }

  .active {
    color: var(--color-text);
  }
</style>
