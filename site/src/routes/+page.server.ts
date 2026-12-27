import benchmark from '$lib/benchmarks/data/svelte.json';
import { highlightedExamples } from '$lib/server/highlight';

export async function load() {
  return { benchmark, codeBlocks: await highlightedExamples() };
}
