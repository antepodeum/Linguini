import adapter from '@sveltejs/adapter-static';

const single = process.env.LINGUINI_FIXTURE_SINGLE === '1';
const locales = single ? ['en'] : ['en', 'fr'];
const routes = ['server-only', 'hydrated', 'explicit-off', 'formatters', 'variants', 'variants-prepared'];

export default {
  kit: {
    adapter: adapter(),
    prerender: {
      entries: locales.flatMap(locale => routes.map(route => `/${locale}/${route}/`)),
      crawl: !single,
    },
  },
};
