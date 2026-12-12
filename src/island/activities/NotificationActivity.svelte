<script lang="ts">
  import Icon from "../../lib/Icon.svelte";

  let {
    app,
    title,
    body,
    icon,
  }: { app: string; title: string; body: string; icon: string | null } = $props();
</script>

<div class="row">
  {#if icon}
    <img src={icon} alt="" />
  {:else}
    <span class="ph"><Icon name="bell" size={18} /></span>
  {/if}
  <div class="text">
    <span class="app muted">{app}</span>
    <span class="title">{title || app}</span>
    {#if body}<span class="body muted">{body}</span>{/if}
  </div>
</div>

<style>
  .row {
    height: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 20px 0 14px;
  }

  img,
  .ph {
    width: 40px;
    height: 40px;
    border-radius: 12px;
    flex-shrink: 0;
    object-fit: contain;
  }

  .ph {
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color-well);
    color: var(--color-text-muted);
  }

  .text {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .app {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }

  .title {
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-medium);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .body {
    font-size: var(--font-size-xs);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
