<script lang="ts">
  import { untrack } from "svelte";
  import { provideLinguini } from "./bindings";
  import type { Locale } from "./catalog";
  import Greeting from "./Greeting.svelte";

  let { initial }: { initial: Locale } = $props();
  provideLinguini(untrack(() => initial));
</script>

<Greeting />
