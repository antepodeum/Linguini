import adapter from '@sveltejs/adapter-static';

export default {
  kit: {
    adapter: adapter(),
    prerender: {entries:['/en/server-only/','/fr/server-only/','/en/hydrated/','/fr/hydrated/','/en/explicit-off/','/fr/explicit-off/','/en/formatters/','/fr/formatters/','/en/variants/','/fr/variants/','/en/variants-prepared/','/fr/variants-prepared/']},
  },
};
