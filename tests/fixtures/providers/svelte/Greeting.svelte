<script lang="ts">
  import { useLinguini } from "./bindings";

  const current = useLinguini();
</script>

<button onclick={() => current.setLocale(current.locale === "en" ? "fr" : "en")}>
  {current.l.hello({ name: "Ada" })}
</button>
