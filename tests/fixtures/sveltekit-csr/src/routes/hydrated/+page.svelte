<script>
  import {l} from '$lib/generated/linguini/svelte';
  let clicks = $state(0);
</script>

<h1>{l.main.client_title}</h1>
<button onclick={() => clicks++}>Clicks {clicks}</button>
<a href="/fr/server-only/" data-sveltekit-reload>French server page</a>
