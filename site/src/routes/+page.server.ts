import benchmark from '../../.svelte-kit/linguini/benchmark.json';
import { highlightedExamples } from '$lib/server/highlight';

export function load() {
  return { benchmark, codeBlocks: highlightedExamples() };
}
