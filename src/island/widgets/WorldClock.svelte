<script lang="ts" module>
  import { Persisted } from "../../lib/persisted.svelte";

  export const clocks = new Persisted<string[]>("clock.zones", [
    "America/New_York",
    "Europe/London",
    "Asia/Tokyo",
  ]);
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../lib/Icon.svelte";

  let now = $state(new Date());
  onMount(() => {
    // Align ticks to the wall-clock second so minutes flip on time.
    let t: ReturnType<typeof setTimeout>;
    const tick = () => {
      now = new Date();
      t = setTimeout(tick, 1000 - (Date.now() % 1000) + 5);
    };
    tick();
    return () => clearTimeout(t);
  });

  const allZones: string[] = (Intl as any).supportedValuesOf?.("timeZone") ?? [];
  const localZone = Intl.DateTimeFormat().resolvedOptions().timeZone;

  let adding = $state(false);
  let query = $state("");
  let matches = $derived(
    query.trim().length < 2
      ? []
      : allZones
          .filter((z) => z.toLowerCase().replace(/_/g, " ").includes(query.trim().toLowerCase()))
          .slice(0, 8)
  );

  const city = (zone: string) => zone.split("/").pop()!.replace(/_/g, " ");

  function parts(zone: string, at: Date) {
    const time = at.toLocaleTimeString([], { timeZone: zone, hour: "2-digit", minute: "2-digit" });
    const hour = Number(
      new Intl.DateTimeFormat("en-US", { timeZone: zone, hour: "numeric", hourCycle: "h23" }).format(at)
    );
    const dayLabel = at.toLocaleDateString([], { timeZone: zone, weekday: "short" });
    // Offset relative to local, in hours.
    const asLocal = new Date(at.toLocaleString("en-US", { timeZone: zone }));
    const local = new Date(at.toLocaleString("en-US", { timeZone: localZone }));
    const diff = Math.round(((asLocal.getTime() - local.getTime()) / 3_600_000) * 2) / 2;
    return { time, isDay: hour >= 6 && hour < 18, dayLabel, diff };
  }

  function add(zone: string) {
    if (!clocks.value.includes(zone)) clocks.value.push(zone);
    adding = false;
    query = "";
  }
</script>

<div class="w">
  <div class="row scroll-x">
    <section class="card clock local">
      <span class="label">Local · {city(localZone)}</span>
      <span class="big">{parts(localZone, now).time}</span>
      <span class="muted sub">{now.toLocaleDateString([], { weekday: "long", month: "short", day: "numeric" })}</span>
    </section>

    {#each clocks.value as zone (zone)}
      {@const p = parts(zone, now)}
      <section class="card clock">
        <div class="head">
          <span class="label">{city(zone)}</span>
          <button class="btn small icon ghost rm" onclick={() => (clocks.value = clocks.value.filter((z) => z !== zone))} aria-label="Remove">
            <Icon name="x" size={11} />
          </button>
        </div>
        <span class="big">{p.time}</span>
        <span class="muted sub">
          <Icon name={p.isDay ? "sun" : "moon"} size={11} />
          {p.dayLabel} · {p.diff === 0 ? "same time" : `${p.diff > 0 ? "+" : ""}${p.diff}h`}
        </span>
      </section>
    {/each}

    <section class="card clock add">
      {#if adding}
        <!-- svelte-ignore a11y_autofocus -->
        <input class="input" placeholder="City or zone" bind:value={query} autofocus />
        <ul class="scroll">
          {#each matches as z (z)}
            <li><button class="match" onclick={() => add(z)}>{z.replace(/_/g, " ")}</button></li>
          {/each}
        </ul>
      {:else}
        <button class="btn" onclick={() => (adding = true)}><Icon name="plus" size={13} /> Add city</button>
      {/if}
    </section>
  </div>
</div>

<style>
  .w {
    height: 100%;
  }

  .row {
    height: 100%;
    display: flex;
    gap: var(--space-sm);
    overflow-x: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--color-track) transparent;
  }

  .clock {
    flex: 0 0 150px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .local {
    background: var(--color-well);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .rm {
    opacity: 0;
  }

  .clock:hover .rm {
    opacity: 1;
  }

  .big {
    font-size: 28px;
    margin-top: auto;
  }

  .sub {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: var(--font-size-xs);
  }

  .add {
    flex-basis: 190px;
    justify-content: center;
  }

  .add ul {
    list-style: none;
    margin: 0;
    padding: 0;
    flex: 1;
  }

  .match {
    width: 100%;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    font-size: var(--font-size-xs);
    text-align: left;
    padding: 4px 6px;
    border-radius: 8px;
    cursor: pointer;
  }

  .match:hover {
    background: var(--color-well);
  }
</style>
