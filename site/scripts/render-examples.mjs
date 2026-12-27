import { createHighlighterCore } from 'shiki/core';
import { createJavaScriptRegexEngine } from 'shiki/engine/javascript';
import svelte from 'shiki/langs/svelte.mjs';
import vue from 'shiki/langs/vue.mjs';
import jsx from 'shiki/langs/jsx.mjs';
import tsx from 'shiki/langs/tsx.mjs';
import darkPlusTheme from 'shiki/themes/dark-plus.mjs';
import { renderHighlight } from '../src/lib/server/highlight-render.mjs';

/**
 * @param {typeof import('../examples/checkout.mjs').examples} examples
 * @param {Record<string, Parameters<typeof renderHighlight>[1]>} highlights
 */
export async function renderExamples(examples, highlights) {
  const shiki = await createHighlighterCore({
    engine: createJavaScriptRegexEngine(), themes: [darkPlusTheme], langs: [svelte, vue, jsx, tsx]
  });
  /** @type {Record<string, string>} */
  const codeBlocks = {};
  try {
    for (const [name, example] of Object.entries(examples)) {
      if (!example.language.startsWith('linguini-')) {
        codeBlocks[name] = shiki.codeToHtml(example.source, { lang: example.language, theme: 'dark-plus' });
        continue;
      }
      codeBlocks[name] = renderHighlight(example.source, highlights[name]);
    }
    return codeBlocks;
  } finally {
    shiki.dispose();
  }
}
