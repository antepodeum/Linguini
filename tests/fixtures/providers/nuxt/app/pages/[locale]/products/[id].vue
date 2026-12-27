<script setup lang="ts">
const current = useLinguini();
const route = useRoute();
const id = computed(() => String(route.params.id));
if (import.meta.client && route.query.wait) {
  await new Promise<void>(resolve => {
    window.addEventListener("show-product", () => resolve(), { once: true });
    document.documentElement.dataset.pending = "product";
  });
}
</script>

<template>
  <main>
    <p>{{ current.l.hello(id) }}</p>
    <button @click="current.setLocale(current.locale === 'fr' ? 'en' : 'fr')">{{ current.l.hello(id) }}</button>
    <NuxtLink :to="'/' + current.locale" no-prefetch>Home</NuxtLink>
  </main>
</template>
