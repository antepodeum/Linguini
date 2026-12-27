import assert from 'node:assert/strict';
import { linkRouterComponents } from './router-components.mjs';

export function linkTanStack(app, keys, mode) {
  const sources = linkRouterComponents(app, keys, mode, 'tanstack');
  const { read, put } = app;
  const root = 'src/routes/__root.tsx';
  const code = read(root)
    .replace(/import \{ setLocale \}[^]*?paraglide\/messages";/, `import { useLocation } from "@tanstack/react-router";
import { LinguiniProvider, useLinguini } from "../bindings";
import { pageCatalog } from "../page-store";
import { pageKey } from "../messages";`)
    .replace('notFoundComponent: () => {', `notFoundComponent: function NotFound() {
    const { l } = useLinguini${mode.startsWith('scoped-') ? '<"not_found">' : ''}();`)
    .replace('m["route.oopsPageNotFound"]()', 'l.route_oops_page_not_found')
    .replace('m["route.returnToHome"]()', 'l.route_return_to_home')
    .replace(/  \/\/ Set the language tag[^]*?setLocale.*\n/,
      '  const source = pageCatalog(pageKey(useLocation().pathname));\n')
    .replace('          <Header />', '        <LinguiniProvider source={source}>\n          <Header />')
    .replace('          <Footer />', '          <Footer />\n        </LinguiniProvider>');
  assert.doesNotMatch(code, /paraglide|\bm\["/i);
  put(root, code);
  sources.set('pages/NotFound.tsx', code);
  put('scripts/Wrapper.tsx', `import { LinguiniProvider } from "../src/bindings";
export default function Wrapper({ children }: { children: React.ReactNode }) {
  return <LinguiniProvider>{children}</LinguiniProvider>;
}`);
  return sources;
}
