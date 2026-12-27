<script lang="ts">
  let { language = $bindable() }: { language: string } = $props();
</script>

<div class="languages" role="group" aria-label="JavaScript / TypeScript">
  {#each ['js', 'ts'] as id (id)}
    <button aria-pressed={language === id} onclick={() => language = id}
      aria-label={id === 'js' ? 'JavaScript' : 'TypeScript'}>{id.toUpperCase()}</button>
  {/each}
</div>

<style>
  .languages {
    display: flex; padding: 3px; border: 1px solid var(--line); border-radius: 10px;
    background: var(--paper); font: 550 .82rem var(--mono);
  }
  button { position: relative; width: 44px; height: 38px; border-radius: 7px; color: var(--quiet); }
  button:hover { color: var(--ink); }
  button[aria-pressed=true] { color: var(--paper); background: var(--ink); }
</style>
