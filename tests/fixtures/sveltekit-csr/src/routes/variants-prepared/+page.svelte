<script>
  import {l} from '$lib/generated/linguini/svelte';
  import VariantActions from '$lib/VariantActions.svelte';
</script>

<h1>{l.main.title}</h1>
<p data-prepared-text>{l.main.client_title}/{l.main.nested.label}</p>
<VariantActions />
<a href="/en/variants/">Additional page</a>
