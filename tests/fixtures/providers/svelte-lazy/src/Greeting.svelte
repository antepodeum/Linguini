<script lang="ts">
  import { l } from "$linguini";
  const firstGreeting = l.greeting.hello({ name: "Ada" });
  const firstLabel = l.other.unused;
</script>

<p>{l.greeting.hello({ name: "Ada" })}</p>
<small>{l.other.unused}</small>
<output>{firstGreeting} / {firstLabel}</output>
