import benchmark from '../../benchmark/svelte.json';
import { highlightedExamples } from '$lib/server/highlight';

export function load() {
  return { benchmark, codeBlocks: highlightedExamples() };
}
