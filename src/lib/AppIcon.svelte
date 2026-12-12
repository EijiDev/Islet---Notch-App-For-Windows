<script lang="ts">
  // A real app icon (native colors: the one exception to the neutral-icon
  // rule), or a neutral rounded square with the app's first letter when
  // there's no icon yet or it fails to load.
  import { appIconSrc } from "./ipc";

  let {
    name,
    icon,
    size = 24,
    radius = 6,
  }: { name: string; icon: string | null; size?: number; radius?: number } = $props();

  let failed = $state(false);
  $effect(() => {
    void icon;
    failed = false;
  });

  let letter = $derived((name.match(/[\p{L}\p{N}]/u)?.[0] ?? "?").toUpperCase());
</script>

{#if icon && !failed}
  <img
    class="app-icon"
    src={appIconSrc(icon)}
    alt=""
    width={size}
    height={size}
    style:border-radius={`${radius}px`}
    onerror={() => (failed = true)}
  />
{:else}
  <span
    class="app-icon letter"
    aria-hidden="true"
    style:width={`${size}px`}
    style:height={`${size}px`}
    style:border-radius={`${radius}px`}
    style:font-size={`${Math.round(size * 0.48)}px`}>{letter}</span
  >
{/if}

<style>
  .app-icon {
    flex-shrink: 0;
    display: block;
    object-fit: contain;
  }

  .letter {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: var(--color-active);
    color: var(--color-text-muted);
    font-weight: var(--font-weight-medium);
    line-height: 1;
  }
</style>
