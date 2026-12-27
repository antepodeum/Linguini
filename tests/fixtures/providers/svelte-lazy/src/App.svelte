<script lang="ts">
  import { setLocale } from "$linguini";

  let show = $state(true);
  const cached = location.search === "?cached" ? import("./Page.svelte") : undefined;
</script>

<button onclick={() => show = !show}>Toggle</button>
<button onclick={() => setLocale("en")}>English</button>
<button onclick={() => setLocale("fr")}>French</button>

{#if show}
  {#await cached ?? import("./Page.svelte") then { default: Page }}
    <Page />
  {/await}
{/if}
