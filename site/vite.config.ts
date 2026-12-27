import { sveltekit } from '@sveltejs/kit/vite';
import linguini from '@antepodeum/linguini-sveltekit/vite';
import { defineConfig } from 'vite';
import { basePath } from './scripts/base-path.mjs';
import { compilerCommand } from './scripts/compiler.mjs';

export default defineConfig(({ command }) => ({
	// Universal hooks can run before the client initializes $app/paths.
	define: { 'import.meta.env.LINGUINI_BASE_PATH': JSON.stringify(basePath) },
	optimizeDeps: { include: ['@antepodeum/linguini-sveltekit'] },
	plugins: [
		linguini({
			command: compilerCommand,
			buildOnStart: command === 'serve'
		}),
		sveltekit()
	]
}));
