<script setup lang="ts">
const current = useLinguini();
const details = ref("");
async function loadDetails() {
  details.value = (await import("../../locales/details")).details;
}
</script>

<template>
  <main>
    <p>{{ current.l.hello("Ada") }}</p>
    <button @click="current.setLocale(current.locale === 'fr' ? 'en' : 'fr')">{{ current.l.hello({ name: "Ada" }) }}</button>
    <NuxtLink :to="'/' + current.locale + '/products/Ada?wait=1'" no-prefetch>Product</NuxtLink>
    <NuxtLink to="/plain" no-prefetch>Plain</NuxtLink>
    <details @toggle="loadDetails"><summary>Details</summary>{{ details }}</details>
  </main>
</template>
