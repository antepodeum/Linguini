import { highlightedExamples } from '$lib/server/highlight';

export function load() {
  return { codeBlocks: highlightedExamples() };
}
