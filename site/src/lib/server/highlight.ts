import { examples } from '../../../examples/checkout.mjs';
import { examplesHash } from './highlight-render.mjs';

type CodeBlocks = Record<string, string>;
type Artifact = { version: number; sourceHash: string; codeBlocks: CodeBlocks };

async function highlight(): Promise<CodeBlocks> {
  if (import.meta.env.DEV) {
    const { nativeHighlights } = await import('../../../scripts/native-highlights.mjs');
    const { renderExamples } = await import('../../../scripts/render-examples.mjs');
    return renderExamples(examples, nativeHighlights(examples));
  }

  const artifacts = import.meta.glob<Artifact>('../../../.svelte-kit/linguini/highlights.json', {
    eager: true, import: 'default'
  });
  const [artifact] = Object.values(artifacts);
  if (artifact?.version !== 1 || artifact.sourceHash !== examplesHash(examples)) {
    throw new Error('Site highlights are stale. Run pnpm highlight:build.');
  }
  return artifact.codeBlocks;
}

// Vite invalidates this module with its example sources on each edit.
let pending: Promise<CodeBlocks> | undefined;
export function highlightedExamples() {
  return pending ??= highlight().catch(error => {
    pending = undefined;
    throw error;
  });
}
