const checkout = 'main.checkout({\n    count: 3, fruit: "apple",\n    size: "big", total: 1234\n  })';
const nextLocale = "locale === 'en' ? 'fr' : 'en'";
const react = `import { useLinguini } from './i18n';

export function Cart() {
  const { l, locale, setLocale } = useLinguini();
  const total = l.${checkout};

  return (
    <button onClick={() => setLocale(
      ${nextLocale}
    )}>
      {total}
    </button>
  );
}`;

function vue(nuxt = false) {
  return `<script setup lang="ts">
${nuxt ? '' : "  import { useLinguini } from './i18n';\n"}  const current = useLinguini();
</script>

<template>
  <button @click="current.setLocale(
    current.locale === 'en' ? 'fr' : 'en'
  )">
    {{ current.l.${checkout.replaceAll('\n', '\n    ')} }}
  </button>
</template>`;
}

function svelte(kit = false) {
  const prefix = kit ? '' : 'current.';
  return `<script lang="ts">
  ${kit ? "import { l, locales, setLocale } from '$linguini';"
    : "import { useLinguini } from './i18n';\n  const current = useLinguini();"}
</script>

<p>{${prefix}l.${checkout}}</p>
${kit ? `{#each locales as locale (locale)}
  <button onclick={() => setLocale(locale)}>
    {locale}
  </button>
{/each}` : `<button onclick={() => current.setLocale(
  current.locale === 'en' ? 'fr' : 'en'
)}>
  {current.locale}
</button>`}`;
}

const solid = `import { useLinguini } from './i18n';

export function Cart() {
  const current = useLinguini();
  const total = () => current().l.${checkout};

  return (
    <button onClick={() => current().setLocale(
      current().locale === 'en' ? 'fr' : 'en'
    )}>
      {total()}
    </button>
  );
}`;

interface Integration {
  file: string;
  source: string;
  adapter: string;
  setup: string;
  entry?: string;
}

export const integrations: Record<string, Integration> = {
  svelte: { file: 'Cart.svelte', source: svelte(), adapter: 'svelte', setup: 'createSvelteLinguini' },
  sveltekit: { file: '+page.svelte', source: svelte(true), adapter: 'sveltekit', entry: '/server', setup: 'createHandle' },
  react: { file: 'Cart.tsx', source: react, adapter: 'react', setup: 'createReactLinguini' },
  nextjs: { file: 'Cart.tsx', source: "'use client';\n\n" + react, adapter: 'next', entry: '/client', setup: 'createNextClient' },
  vue: { file: 'Cart.vue', source: vue(), adapter: 'vue', setup: 'createVueLinguini' },
  nuxt: { file: 'Cart.vue', source: vue(true), adapter: 'nuxt', setup: 'createNuxtLinguini' },
  solid: { file: 'Cart.tsx', source: solid, adapter: 'solid', setup: 'createSolidLinguini' },
  tanstack: { file: 'Cart.tsx', source: react, adapter: 'tanstack-start', setup: 'createTanStackLinguini' }
};
