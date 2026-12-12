<script lang="ts">
  import { activities, ACTIVITY_SIZE, type Activity } from "../data/activities.svelte";
  import MediaActivity from "./MediaActivity.svelte";
  import ChargingActivity from "./ChargingActivity.svelte";
  import OsdActivity from "./OsdActivity.svelte";
  import NotificationActivity from "./NotificationActivity.svelte";
  import TimerActivity from "./TimerActivity.svelte";

  let { activity, onOpenPanel }: { activity: Activity; onOpenPanel: () => void } = $props();

  let size = $derived(ACTIVITY_SIZE[activity.kind]);

  // Media: the body opens the full panel (controls handle their own
  // clicks). Everything else: click to dismiss early.
  function click() {
    if (activity.kind === "media") {
      activities.dismiss();
      onOpenPanel();
    } else {
      activities.dismiss();
    }
  }

  function key(e: KeyboardEvent) {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      click();
    } else if (e.key === "Escape") {
      activities.dismiss();
    }
  }
</script>

<!-- The notch shape (Island.svelte) draws the surface; this is content only. -->
<div
  class="host"
  style:width={`${size.width}px`}
  style:height={`${size.height}px`}
  role="button"
  tabindex="0"
  onclick={click}
  onkeydown={key}
  onmouseenter={() => activities.hover(true)}
  onmouseleave={() => activities.hover(false)}
>
  {#if activity.kind === "media"}
    <MediaActivity />
  {:else if activity.kind === "charging"}
    <ChargingActivity acOnline={activity.acOnline} percent={activity.percent} />
  {:else if activity.kind === "osd"}
    <OsdActivity target={activity.target} level={activity.level} muted={activity.muted} />
  {:else if activity.kind === "notification"}
    <NotificationActivity app={activity.app} title={activity.title} body={activity.body} icon={activity.icon} />
  {:else if activity.kind === "timer"}
    <TimerActivity label={activity.label} pomodoro={activity.pomodoro} onDone={() => activities.dismiss()} />
  {/if}
</div>

<style>
  .host {
    overflow: hidden;
    cursor: pointer;
    animation: content-in 260ms ease-out 80ms backwards;
  }

  /* The shape springs open; the content just fades in behind it. */
  @keyframes content-in {
    from {
      opacity: 0;
    }
  }

  .host:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -4px;
    border-radius: 14px;
  }

  @media (prefers-reduced-motion: reduce) {
    .host {
      animation: none;
    }
  }
</style>
