<script lang="ts">
  import ServerCopy from '$lib/ServerCopy.svelte';
  let clicks = $state(0);
</script>

<ServerCopy />
<button onclick={() => clicks++}>Clicks {clicks}</button>
