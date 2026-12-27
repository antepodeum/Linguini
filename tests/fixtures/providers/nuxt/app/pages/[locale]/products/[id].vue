<script setup lang="ts">
const current = useLinguini();
const route = useRoute();
const id = computed(() => String(route.params.id));
</script>

<template>
  <main>
    <p>{{ current.l.hello(id) }}</p>
    <button @click="current.setLocale(current.locale === 'fr' ? 'en' : 'fr')">{{ current.l.hello(id) }}</button>
  </main>
</template>
