<script lang="ts">
  import {l} from '$lib/generated/linguini/svelte';
  import VariantActions from '$lib/VariantActions.svelte';
  let {data}=$props<{data:{seed:string}}>();
</script>

<h1>{l.main.client_title}</h1>
<p data-variant-ssr>{data.seed}</p>
<VariantActions />
<a href="/en/variants-prepared/">Prepared page</a>
