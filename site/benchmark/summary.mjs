import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { hosts } from './hosts.mjs';

export function summarize(host, categories) {
  const [framework] = hosts[host];
  const slug = framework.startsWith('vite-') ? framework.replace('-', '_') : host;
  const dir = mkdtempSync(join(process.env.BLOOM, 'summary-'));
  const prefix = join(dir, 'bloom');
  const results = new Map();
  try {
    for (const category of categories) {
      // Filtering before aggregation prevents the global library-size field
      // from borrowing the empty component of another mode.
      execFileSync('bun', ['report/scripts/summarize.ts', '--framework', framework,
        '--category', category, '--out', prefix], { cwd: process.env.BLOOM, stdio: ['ignore', 'ignore', 'pipe'] });
      const mode = category === 'base' ? 'static' : category;
      const file = prefix + '-' + slug + '-' + mode + '.json';
      const { meta, libs } = JSON.parse(readFileSync(file));
      assert.equal(meta.framework, framework);
      for (const [id, lib] of Object.entries(libs)) {
        const data = lib[mode];
        if (!data || data.isFallback) continue;
        assert.equal(data.measuredCategory, category);
        assert.ok(!results.has(data.appName), data.appName);
        results.set(data.appName, { id, data, global: lib.global });
      }
    }
    return results;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
