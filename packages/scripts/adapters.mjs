import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

// Reviewed release order. Publish shared dependencies before their consumers.
export const adapters = Object.freeze([
  'web', 'vite', 'svelte', 'vue', 'react', 'solid', 'tsc',
  'sveltekit', 'next', 'tanstack-start', 'nuxt',
]);

export const runtimes = adapters.filter(name => !['vite', 'tsc'].includes(name));

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  console.log(adapters.join(' '));
}
