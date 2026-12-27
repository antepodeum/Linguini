import { linguiniAliases } from '@antepodeum/linguini-sveltekit/vite';
import adapter from '@sveltejs/adapter-static';
import { basePath } from './scripts/base-path.mjs';

/** @type {import('@sveltejs/kit').Config} */
const config = {
	compilerOptions: {
		// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
		runes: ({ filename }) => (filename.split(/[/\\]/).includes('node_modules') ? undefined : true)
	},
	kit: {
		adapter: adapter(),
		alias: await linguiniAliases(),
		paths: {
			base: basePath
		}
	}
};

export default config;
