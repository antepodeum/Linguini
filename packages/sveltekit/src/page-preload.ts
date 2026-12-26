import { Parser } from 'htmlparser2';
import type {PagePayload} from './types.js';

/** Live Kit responses put hydration preloads in HTTP headers rather than HTML. */
export function pagePreloadHeader(payload: PagePayload, existing: string | null, requestUrl: URL): string | undefined {
  if (!existing || !/<[^>]*\/immutable\/entry\/[^>]+>[^,]*\brel\s*=\s*(?:"modulepreload"|modulepreload)/i.test(existing)) return;
  const resolved = new URL(payload.url,requestUrl);
  const href = resolved.origin === requestUrl.origin
    ? resolved.pathname + resolved.search + resolved.hash
    : resolved.href;
  return `<${href}>; rel="modulepreload"; media="(scripting: enabled)"`;
}

const MAX_HEAD_LENGTH = 256 * 1024;

/** Add the selected catalog beside Kit's own hydration preload, preserving streamed HTML. */
export function createPagePreload(payload: PagePayload) {
  const href = payload.url.replaceAll('&','&amp;').replaceAll('"','&quot;').replaceAll('<','&lt;').replaceAll('>','&gt;');
  const link = `<link rel="modulepreload" media="(scripting: enabled)" href="${href}">`;
  let offset = 0;
  let inertDepth = 0;
  let insertion = -1;
  let parser: Parser | undefined = new Parser({
    onopentag(name, attributes) {
      if (name === 'template' || name === 'noscript') inertDepth++;
      if (inertDepth || !parser) return;
      if (name === 'body') {
        stop();
      } else if (name === 'link' && attributes.rel?.toLowerCase() === 'modulepreload'
        && /\/immutable\/entry\/[^/?#]+$/.test(attributes.href?.split(/[?#]/, 1)[0] ?? '')) {
        insertion = parser.endIndex + 1;
        stop();
      }
    },
    onclosetag(name) {
      if (name === 'template' || name === 'noscript') inertDepth--;
      if (name === 'head' && !inertDepth) stop();
    },
  });

  function stop() {
    parser?.pause();
    parser = undefined;
  }

  return ({html,done}: {html:string;done:boolean}): string => {
    if (!parser) return html;
    // A preload is optional. Bound parser state even if a tag never closes.
    const part = html.slice(0, MAX_HEAD_LENGTH - offset);
    parser.write(part);
    if (insertion >= 0) {
      const end = insertion - offset;
      return html.slice(0,end) + link + html.slice(end);
    }
    offset += part.length;
    if (done || offset === MAX_HEAD_LENGTH) stop();
    return html;
  };
}
