<script>
  import {l} from '$lib/generated/linguini/svelte';
  let {children} = $props();
</script>

<header data-layout>{l.main.layout}</header>
{@render children()}
