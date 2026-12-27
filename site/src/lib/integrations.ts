interface Integration {
  file: string;
  adapter: string;
  setup: string;
  entry?: string;
}

export const integrations: Record<string, Integration> = {
  svelte: { file: 'Cart.svelte', adapter: 'svelte', setup: 'createSvelteLinguini' },
  sveltekit: { file: '+page.svelte', adapter: 'sveltekit', entry: '/server', setup: 'createHandle' },
  react: { file: 'Cart.tsx', adapter: 'react', setup: 'createReactLinguini' },
  nextjs: { file: 'Cart.tsx', adapter: 'next', entry: '/client', setup: 'createNextClient' },
  vue: { file: 'Cart.vue', adapter: 'vue', setup: 'createVueLinguini' },
  nuxt: { file: 'Cart.vue', adapter: 'nuxt', setup: 'createNuxtLinguini' },
  solid: { file: 'Cart.tsx', adapter: 'solid', setup: 'createSolidLinguini' },
  tanstack: { file: 'Cart.tsx', adapter: 'tanstack-start', setup: 'createTanStackLinguini' }
};

export function filename(id: string, language: string) {
  const file = integrations[id].file;
  return language === 'js' ? file.replace('.tsx', '.jsx') : file;
}
