import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { runCompiler } from './compiler.mjs';

/** @param {typeof import('../examples/checkout.mjs').examples} examples */
export function nativeHighlights(examples) {
  const directory = mkdtempSync(join(tmpdir(), 'linguini-highlight-'));
  /** @type {Record<string, Parameters<typeof import("../src/lib/server/highlight-render.mjs").renderHighlight>[1]>} */
  const highlights = {};
  try {
    for (const [name, example] of Object.entries(examples)) {
      if (!example.language.startsWith('linguini-')) continue;
      const path = join(directory, example.language === 'linguini-schema' ? 'main.lgs' : 'en.lgl');
      writeFileSync(path, example.source);
      const result = runCompiler(['highlight', path], { cwd: directory, maxBuffer: 8 * 1024 * 1024 });
      highlights[name] = JSON.parse(result.stdout.toString());
    }
    return highlights;
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}
