// Keep the default report in SSR data and emit only URLs for the alternatives.
export const assets = import.meta.glob<string>(['/benchmark/*.json', '!/benchmark/svelte.json'], {
  query: '?url&no-inline',
  eager: true,
  import: 'default'
});
