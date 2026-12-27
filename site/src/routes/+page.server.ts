import benchmark from '$lib/benchmarks/data/svelte.json';
import { highlightedExamples } from '$lib/server/highlight';

export function load() {
  return { benchmark, codeBlocks: highlightedExamples() };
}
