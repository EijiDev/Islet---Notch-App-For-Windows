<script lang="ts" module>
  import { listen } from "@tauri-apps/api/event";
  import { Persisted } from "../../lib/persisted.svelte";

  export interface Engine {
    id: string;
    name: string;
    /** URL template; %s is replaced with the encoded query. */
    url: string;
    builtin?: boolean;
  }

  export interface SavedLink {
    id: string;
    title: string;
    url: string;
  }

  const BUILTIN: Engine[] = [
    { id: "google", name: "Google", url: "https://www.google.com/search?q=%s", builtin: true },
    { id: "youtube", name: "YouTube", url: "https://www.youtube.com/results?search_query=%s", builtin: true },
    { id: "github", name: "GitHub", url: "https://github.com/search?q=%s", builtin: true },
    { id: "so", name: "Stack Overflow", url: "https://stackoverflow.com/search?q=%s", builtin: true },
    { id: "chatgpt", name: "ChatGPT", url: "https://chatgpt.com/?q=%s", builtin: true },
    { id: "perplexity", name: "Perplexity", url: "https://www.perplexity.ai/search?q=%s", builtin: true },
  ];

  export const customEngines = new Persisted<Engine[]>("links.engines", []);
  export const engineChoice = new Persisted<string>("links.engine", "google");
  export const savedLinks = new Persisted<SavedLink[]>("links.saved", []);
  // Written by the Rust clipboard listener; we only read it (and delete).
  export const capturedLinks = new Persisted<{ url: string; ts: number }[]>("links.captured", []);
  void listen("links:captured", () => void capturedLinks.reload());

  export const allEngines = () => [...BUILTIN, ...customEngines.value];
</script>

<script lang="ts">
  import Icon from "../../lib/Icon.svelte";
  import { openUrl } from "../../lib/ipc";
  import { hostOf, timeAgo, uid } from "../../lib/format";

  let query = $state("");
  let error = $state<string | null>(null);
  let addingEngine = $state(false);
  let engineName = $state("");
  let engineUrl = $state("");
  let addingLink = $state(false);
  let linkTitle = $state("");
  let linkUrl = $state("");

  let engines = $derived(allEngines());
  let engine = $derived(engines.find((e) => e.id === engineChoice.value) ?? engines[0]);

  const looksLikeUrl = (s: string) => /^https?:\/\/\S+$/i.test(s) || /^[\w-]+(\.[\w-]+)+(\/\S*)?$/.test(s);

  async function go(e?: SubmitEvent) {
    e?.preventDefault();
    const q = query.trim();
    if (!q) return;
    error = null;
    const url = looksLikeUrl(q)
      ? /^https?:\/\//i.test(q) ? q : `https://${q}`
      : engine.url.replace("%s", encodeURIComponent(q));
    try {
      await openUrl(url);
      query = "";
    } catch (err) {
      error = String(err);
    }
  }

  function addEngine(e: SubmitEvent) {
    e.preventDefault();
    const url = engineUrl.trim();
    if (!engineName.trim() || !/^https?:\/\//i.test(url) || !url.includes("%s")) {
      error = "Custom engine URL must start with http(s):// and contain %s";
      return;
    }
    const id = uid();
    customEngines.value.push({ id, name: engineName.trim(), url });
    engineChoice.value = id;
    engineName = engineUrl = "";
    addingEngine = false;
    error = null;
  }

  function removeEngine(id: string) {
    customEngines.value = customEngines.value.filter((e) => e.id !== id);
    if (engineChoice.value === id) engineChoice.value = "google";
  }

  function saveLink(url: string, title = "") {
    if (savedLinks.value.some((l) => l.url === url)) return;
    savedLinks.value.unshift({ id: uid(), url, title: title.trim() || hostOf(url) });
  }

  function addLink(e: SubmitEvent) {
    e.preventDefault();
    let url = linkUrl.trim();
    if (!url) return;
    if (!/^https?:\/\//i.test(url)) url = `https://${url}`;
    saveLink(url, linkTitle);
    linkTitle = linkUrl = "";
    addingLink = false;
  }
</script>

<div class="w">
  <form class="search" onsubmit={go}>
    <Icon name="search" size={15} />
    <input class="input" placeholder={`Search ${engine.name} or type a URL`} bind:value={query} />
    <button class="btn primary" type="submit">Go</button>
  </form>

  <div class="engines">
    {#each engines as e (e.id)}
      <span class="eng">
        <button class="chip" class:on={e.id === engine.id} onclick={() => (engineChoice.value = e.id)}>{e.name}</button>
        {#if !e.builtin}
          <button class="x" onclick={() => removeEngine(e.id)} aria-label={`Remove ${e.name}`}><Icon name="x" size={9} /></button>
        {/if}
      </span>
    {/each}
    {#if addingEngine}
      <form class="inline" onsubmit={addEngine}>
        <input class="input sm" placeholder="Name" bind:value={engineName} />
        <input class="input sm wide" placeholder="https://example.com/search?q=%s" bind:value={engineUrl} />
        <button class="btn small" type="submit">Add</button>
        <button class="btn small ghost" type="button" onclick={() => (addingEngine = false)}>Cancel</button>
      </form>
    {:else}
      <button class="chip" onclick={() => (addingEngine = true)} aria-label="Add custom engine"><Icon name="plus" size={11} /> Custom</button>
    {/if}
  </div>

  {#if error}<span class="err">{error}</span>{/if}

  <div class="cols">
    <section class="card col">
      <div class="head">
        <span class="label">Saved</span>
        <button class="btn small icon ghost" onclick={() => (addingLink = !addingLink)} aria-label="Add link"><Icon name="plus" size={12} /></button>
      </div>
      {#if addingLink}
        <form class="inline" onsubmit={addLink}>
          <input class="input sm" placeholder="Title" bind:value={linkTitle} />
          <input class="input sm wide" placeholder="URL" bind:value={linkUrl} />
          <button class="btn small" type="submit">Save</button>
        </form>
      {/if}
      <ul class="scroll">
        {#each savedLinks.value as l (l.id)}
          <li>
            <button class="link" onclick={() => openUrl(l.url)} title={l.url}>
              <b>{l.title}</b><span class="muted">{hostOf(l.url)}</span>
            </button>
            <button class="btn small icon ghost" onclick={() => (savedLinks.value = savedLinks.value.filter((x) => x.id !== l.id))} aria-label="Remove"><Icon name="x" size={11} /></button>
          </li>
        {:else}
          <li class="muted hint">Save links you open often.</li>
        {/each}
      </ul>
    </section>

    <section class="card col">
      <span class="label">Recently copied</span>
      <ul class="scroll">
        {#each capturedLinks.value as c (c.url)}
          <li>
            <button class="link" onclick={() => openUrl(c.url)} title={c.url}>
              <b>{hostOf(c.url)}</b><span class="muted">{timeAgo(c.ts)}</span>
            </button>
            <button class="btn small icon ghost" onclick={() => saveLink(c.url)} aria-label="Save link"><Icon name="pin" size={11} /></button>
            <button class="btn small icon ghost" onclick={() => (capturedLinks.value = capturedLinks.value.filter((x) => x.url !== c.url))} aria-label="Dismiss"><Icon name="x" size={11} /></button>
          </li>
        {:else}
          <li class="muted hint">Copy a URL anywhere and it lands here.</li>
        {/each}
      </ul>
    </section>
  </div>
</div>

<style>
  .w {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .search {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--color-text-muted);
  }

  .search > :global(svg) {
    position: absolute;
    left: 11px;
  }

  .search .input {
    flex: 1;
    padding-left: 32px;
  }

  .engines {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    align-items: center;
  }

  .eng {
    position: relative;
  }

  .x {
    position: absolute;
    top: -4px;
    right: -4px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    border: none;
    padding: 0;
    display: none;
    align-items: center;
    justify-content: center;
    background: var(--color-border);
    color: var(--color-text);
    cursor: pointer;
  }

  .eng:hover .x {
    display: flex;
  }

  .inline {
    display: flex;
    gap: 4px;
    align-items: center;
  }

  .input.sm {
    height: 24px;
    width: 90px;
    font-size: var(--font-size-xs);
  }

  .input.sm.wide {
    flex: 1;
    width: auto;
    min-width: 160px;
  }

  .err {
    font-size: var(--font-size-xs);
    color: var(--color-danger);
  }

  .cols {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-grid);
  }

  .col {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: var(--space-sm) var(--space-md);
  }

  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    flex: 1;
    min-height: 0;
  }

  li {
    display: flex;
    align-items: center;
  }

  .link {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: 8px;
    align-items: baseline;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    font-size: var(--font-size-sm);
    text-align: left;
    padding: 3px 4px;
    border-radius: 8px;
    cursor: pointer;
    white-space: nowrap;
    overflow: hidden;
  }

  .link:hover {
    background: var(--color-well);
  }

  .link b {
    font-weight: var(--font-weight-medium);
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .link span {
    font-size: var(--font-size-xs);
  }

  .hint {
    font-size: var(--font-size-xs);
  }
</style>
