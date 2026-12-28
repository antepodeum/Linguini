import assert from 'node:assert/strict';
import { linkRouterComponents } from './router-components.mjs';

export function linkTanStack(app, keys, mode) {
  const sources = linkRouterComponents(app, keys, 'tanstack');
  const { read, put } = app;
  if (mode === 'component') {
    const bindings = 'src/bindings.ts';
    put(bindings, read(bindings).replace('const client = createTanStackLinguini(pageCatalog());',
      `import { withPageNavigation } from "@antepodeum/linguini-react/router";
const client = withPageNavigation(createTanStackLinguini(pageCatalog()));
export const createPageHook = client.createPageHook;`));
  }
  const root = 'src/routes/__root.tsx';
  const code = read(root)
    .replace(/import \{ setLocale \}[^]*?paraglide\/messages";/, `import { LinguiniProvider, useLinguini } from "../bindings";
import { pageCatalog } from "../page-store";`)
    .replace('notFoundComponent: () => {', `notFoundComponent: function NotFound() {
    const { l } = useLinguini();`)
    .replace('m["route.oopsPageNotFound"]()', 'l.route_oops_page_not_found')
    .replace('m["route.returnToHome"]()', 'l.route_return_to_home')
    .replace(/  \/\/ Set the language tag[^]*?setLocale.*\n/,
      '  const source = pageCatalog();\n')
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
