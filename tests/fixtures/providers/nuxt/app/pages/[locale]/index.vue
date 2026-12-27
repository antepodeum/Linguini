<script setup lang="ts">
const current = useLinguini();
</script>

<template>
  <main>
    <p>{{ current.l.hello("Ada") }}</p>
    <button @click="current.setLocale(current.locale === 'fr' ? 'en' : 'fr')">{{ current.l.hello({ name: "Ada" }) }}</button>
  </main>
</template>
