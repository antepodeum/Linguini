import artifact from '../../../.svelte-kit/linguini/highlights.json';
import { examples } from './examples.mjs';
import { examplesHash } from './highlight-render.mjs';

type CodeBlocks = Record<keyof typeof examples, string>;

export function highlightedExamples(): CodeBlocks {
  if (artifact.version !== 1 || artifact.sourceHash !== examplesHash(examples)) {
    throw new Error('Site highlights are stale. Run pnpm highlight:build.');
  }
  return artifact.codeBlocks;
}
