<script lang="ts">
  import Icon from "../../lib/Icon.svelte";
  import { notes, addNote, deleteNote, noteTitle } from "../data/notes.svelte";
  import { timeAgo } from "../../lib/format";

  let selectedId = $state<string | null>(null);
  let selected = $derived(notes.value.find((n) => n.id === selectedId) ?? notes.value[0] ?? null);

  let editor: HTMLTextAreaElement | undefined = $state();

  function create() {
    const n = addNote();
    selectedId = n.id;
    queueMicrotask(() => editor?.focus());
  }

  function onInput(e: Event) {
    if (!selected) return;
    selected.text = (e.currentTarget as HTMLTextAreaElement).value;
    selected.updated = Date.now();
  }
</script>

<div class="w">
  <aside class="side">
    <button class="btn small" onclick={create}><Icon name="plus" size={13} /> New note</button>
    <ul class="scroll">
      {#each notes.value as n (n.id)}
        <li>
          <button class="item" class:on={selected?.id === n.id} onclick={() => (selectedId = n.id)}>
            <span class="title">{noteTitle(n)}</span>
            <span class="muted when">{timeAgo(n.updated)}</span>
          </button>
        </li>
      {/each}
    </ul>
  </aside>

  {#if selected}
    <div class="editor">
      <textarea
        bind:this={editor}
        class="input"
        placeholder="Write something…"
        value={selected.text}
        oninput={onInput}
        spellcheck="false"
      ></textarea>
      <button class="btn small icon ghost del" onclick={() => deleteNote(selected!.id)} aria-label="Delete note">
        <Icon name="trash" size={13} />
      </button>
    </div>
  {:else}
    <div class="empty editor">
      <Icon name="note" size={16} />
      A blank page, ready when you are
      <button class="btn small primary" onclick={create}>New note</button>
    </div>
  {/if}
</div>

<style>
  .w {
    height: 100%;
    display: grid;
    grid-template-columns: 200px 1fr;
    gap: var(--space-sm);
  }

  .side {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    min-height: 0;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    flex: 1;
  }

  .item {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 1px;
    padding: 6px 10px;
    border: none;
    border-radius: 10px;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .item:hover {
    background: var(--color-well);
  }

  .item.on {
    background: var(--color-active);
  }

  .title {
    font-size: var(--font-size-sm);
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .when {
    font-size: var(--font-size-xs);
  }

  .editor {
    position: relative;
    min-height: 0;
    display: flex;
  }

  textarea {
    flex: 1;
    font-size: var(--font-size-sm);
  }

  .del {
    position: absolute;
    right: 6px;
    bottom: 6px;
  }
</style>
