import { sveltekit } from '@sveltejs/kit/vite';
import linguini from '@antepodeum/linguini-sveltekit/vite';
import { resolve } from 'node:path';
import { defineConfig, type Plugin } from 'vite';
import { basePath } from './scripts/base-path.mjs';
import { compilerCommand } from './scripts/compiler.mjs';

// SvelteKit's server load data has no client-side importer to accept an HMR update.
function exampleUpdates(): Plugin {
	const inputs = new Set([
		'examples/checkout.mjs',
		'scripts/native-highlights.mjs',
		'scripts/render-examples.mjs',
		'src/lib/server/highlight-render.mjs',
		'src/lib/server/highlight.ts'
	].map(file => resolve(file)));
	return {
		name: 'site-example-updates',
		apply: 'serve',
		async handleHotUpdate({ file, modules, server, timestamp }) {
			if (!inputs.has(file)) return;
			const invalidated = new Set<import('vite').ModuleNode>();
			for (const module of modules) {
				server.moduleGraph.invalidateModule(module, invalidated, timestamp, true);
			}
			// A broken edit should show Vite's overlay over the last good page.
			const examples = await server.ssrLoadModule('/src/lib/server/highlight.ts');
			await examples.highlightedExamples();
			server.ws.send({ type: 'full-reload' });
			return [];
		}
	};
}

export default defineConfig(({ command }) => ({
	// Universal hooks can run before the client initializes $app/paths.
	define: { 'import.meta.env.LINGUINI_BASE_PATH': JSON.stringify(basePath) },
	optimizeDeps: { include: ['@antepodeum/linguini-sveltekit'] },
	plugins: [
		linguini({
			command: compilerCommand,
			buildOnStart: command === 'serve'
		}),
		exampleUpdates(),
		sveltekit()
	]
}));
