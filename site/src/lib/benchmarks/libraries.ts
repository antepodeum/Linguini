export const frameworks: Record<string, string> = {
  svelte: 'Svelte',
  sveltekit: 'SvelteKit',
  react: 'React',
  nextjs: 'Next.js',
  vue: 'Vue',
  nuxt: 'Nuxt',
  solid: 'Solid',
  tanstack: 'TanStack Start'
};

interface Brand {
  color: string;
  icon?: string;
  dark?: boolean;
  name?: string;
}

const intlayer = { color: '#dadade', icon: 'benchmark/intlayer.svg' };
const paraglide = { color: '#e5a839', icon: 'benchmark/paraglide.webp' };
const i18next = { color: '#63c9b0', icon: 'benchmark/i18next.webp' };
const intl = { color: '#eaa0ce', icon: 'benchmark/next-intl.webp' };
const gt = { color: '#63c5ef', icon: 'benchmark/general-translation.webp', dark: true };

export const libraries: Record<string, Brand> = {
  base: { color: '#7286a1' },
  linguini: { name: 'Linguini', color: '#b7dca3', icon: 'favicon.svg?v=2' },
  intlayer: { ...intlayer, name: 'Intlayer' },
  'next-intlayer': intlayer,
  '@intlayer/lingui': { ...intlayer, color: '#b69bff' },
  '@intlayer/react-i18next': { ...intlayer, color: '#859bef' },
  '@intlayer/use-intl': { ...intlayer, color: '#60bada' },
  '@intlayer/next-i18next': { ...intlayer, color: '#859bef' },
  '@intlayer/next-intl': { ...intlayer, color: '#60bada' },
  '@intlayer/svelte-i18n': { ...intlayer, color: '#b69bff' },
  '@intlayer/vue-i18n': { ...intlayer, color: '#b69bff' },
  'paraglide-js': { ...paraglide, name: 'Paraglide JS' },
  'paraglide-next': paraglide,
  paraglide: { ...paraglide, name: 'Paraglide' },
  'svelte-i18n': { color: '#ff5426', icon: 'benchmark/svelte-i18n.webp' },
  tolgee: { name: 'Tolgee', color: '#ec407a', icon: 'benchmark/tolgee.webp' },
  wuchale: { name: 'Wuchale', color: '#80dcd1', icon: 'benchmark/wuchale.webp' },
  lingui: { name: 'Lingui', color: '#e78353', icon: 'benchmark/lingui.webp' },
  'react-i18next': i18next,
  'next-i18next': i18next,
  i18next,
  'react-intl': { name: 'React Intl', color: '#cee16b', icon: 'benchmark/format-js.webp', dark: true },
  'use-intl': intl,
  'next-intl': intl,
  'fluent-vue': { color: '#eda1b4', icon: 'benchmark/fluent-vue.webp' },
  'vue-i18n': { name: 'Vue I18n', color: '#47c297', icon: 'benchmark/vue-i18n.webp' },
  'primitives-i18n': { name: '@solid-primitives/i18n', color: '#8db7ff', icon: 'benchmark/solid-primitives.webp' },
  'gt-react': gt,
  'gt-next': gt,
  'lingo.dev': { name: 'Lingo.dev', color: '#ed8eab', icon: 'benchmark/lingo-dev.webp', dark: true },
  'next-international': { color: '#cee16b', icon: 'benchmark/next-international.webp', dark: true },
  'next-translate': { color: '#f28787', icon: 'benchmark/next-translate.webp' }
};
