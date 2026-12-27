<script lang="ts">
  import { base } from '$app/paths';
  import { l } from '$linguini';
  import { frameworks } from '$lib/benchmarks/libraries';

  let { selected, loading = '', select }: {
    selected: string;
    loading?: string;
    select: (id: string) => void;
  } = $props();
</script>

<div class="hosts" role="group" aria-label={l.main.comparison.framework}>
  {#each Object.entries(frameworks) as [id, label] (id)}
    <button data-host={id} aria-pressed={selected === id} aria-busy={loading === id}
      onclick={() => select(id)}>
      {#if id === 'tanstack' || id === 'nextjs' || id === 'solid'}
        <img src="{base}/icons/{id}.{id === 'tanstack' ? 'png' : 'svg'}" alt="" width="18" height="18" />
      {:else}
        <svg width="18" height="18" aria-hidden="true">
          <use href="{base}/icons/frameworks.svg#{id === 'sveltekit' ? 'svelte' : id}" />
        </svg>
      {/if}
      {label}
    </button>
  {/each}
</div>

<style>
  .hosts { display: flex; padding: 3px; border-radius: 10px; background: var(--wash); }
  button {
    display: flex; align-items: center; justify-content: center; gap: .45rem;
    font-size: .88rem; font-weight: 480; min-height: 44px;
    padding: .3rem .72rem; border-radius: 7px; color: var(--quiet);
  }
  @media (prefers-reduced-motion: no-preference) {
    button :is(img, svg) { transition: transform 200ms cubic-bezier(.22, 1, .36, 1); }
    button:is(:hover, :focus-visible) :is(img, svg) { transform: translateY(-2px); }
  }
  button:hover { color: var(--ink); }
  button[aria-pressed=true] { background: var(--ink); color: var(--paper); }
  button[aria-busy=true] { text-decoration: underline; text-underline-offset: .3em; }
  [data-host=nextjs] img { background: white; border-radius: 50%; border: 1px solid white; }
  [aria-pressed=true]:is([data-host=react],[data-host=nuxt]) svg { filter: brightness(.58); }
  @media (max-width: 1190px) {
    .hosts { width: 100%; }
    button { flex: auto; }
  }
  @media (max-width: 880px) {
    .hosts { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); }
    button { font-size: .84rem; padding-inline: .15rem; }
  }
  @media (max-width: 630px) {
    button { flex-direction: column; font-size: .77rem; gap: .25rem; min-height: 60px; line-height: 1.15; }
  }
</style>
