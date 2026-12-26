import {fileURLToPath} from 'node:url';
import {normalizePath} from 'vite';
import type {Plugin,ResolvedConfig} from 'vite';

export const CLIENT_LOAD = '\0linguini-kit-client-load.js';
// Keep the real loader's promise and an opaque result while demand is being planned.
export const CLIENT_LOAD_MODEL = 'export function createClientLoad() {return async event => globalThis.__linguiniAnalysisLoad(event);}';

const loaders = {
  direct: '../direct-load.js',
  initial: '../load.js',
  deferred: '../deferred-load.js',
} as const;

/** Select optional navigation work after page demand is known, before tree shaking. */
export function clientLoad(select:()=>Promise<keyof typeof loaders>,coverage:()=>boolean = () => true): Plugin {
  let config: ResolvedConfig;
  const capabilities = normalizePath(fileURLToPath(new URL('../deferred-capabilities.js',import.meta.url)));
  return {
    name:'linguini-sveltekit-client-load',enforce:'pre',apply:'build',
    configResolved(value) {config=value;},
    resolveId(source) {
      if (source === CLIENT_LOAD) return source;
      if (!config.build.ssr && source === '@antepodeum/linguini-sveltekit/load') return CLIENT_LOAD;
    },
    async load(id) {
      if (id === capabilities && !config.build.ssr && !coverage()) {
        return 'export const coverageEnabled = false;';
      }
      if (id !== CLIENT_LOAD) return;
      const source = loaders[await select()];
      const file = normalizePath(fileURLToPath(new URL(source,import.meta.url)));
      return `export {createClientLoad} from ${JSON.stringify(file)};`;
    },
  };
}
