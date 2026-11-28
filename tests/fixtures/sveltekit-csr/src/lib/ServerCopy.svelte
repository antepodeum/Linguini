<script lang="ts">
  import {l} from '$lib/generated/linguini/svelte';
  const keys = ['label'] as const;
</script>

<h1>{l.main.title}</h1>
<p data-greet>{l.main.greet({name:'Ada'})}</p>
<p data-count>{l.main.count('apple',2)}</p>
<p data-direct>{l.main.direct({item:'apple',value:2})}</p>
<p data-inline>{l.main.inline(2)}</p>
<p data-stamp>{l.main.stamp('2024-01-02')}</p>
{#each keys as key (key)}<p data-nested>{l.main.nested[key]}</p>{/each}
