import assert from "node:assert/strict";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { localePreload } from "../src/locale-preload.js";
import { linguini } from "../src/index.js";

const config = { base: "/shop/", build: {}, html: { cspNonce: "fixture" } };
const entry = { type: "chunk", imports: ["layout"], dynamicImports: ["lazy", "title.js", "external"] };
const bundle = {
  entry,
  layout: { type: "chunk", imports: ["entry"], dynamicImports: ["title.js", "footer.js", "en.js"] },
  lazy: { type: "chunk", imports: [], dynamicImports: ["hidden.js"] },
  "title.js": { facadeModuleId: "fr" },
  "footer.js": { facadeModuleId: "fr" },
  "en.js": { facadeModuleId: "en" },
  "hidden.js": { facadeModuleId: "fr" }
};
const context = { chunk: entry, bundle };
const hint = (options = config, html = context) => localePreload(html, options, id => id);

test("the path hint follows static imports once and selects only matching catalogs", () => {
  const [script] = hint();
  assert.deepEqual(script.attrs, { type: "module", async: true });
  function links(pathname) {
    const files = [];
    runInNewContext(script.children, {
      location: { pathname },
      document: {
        querySelector(selector) {
          assert.equal(selector, "meta[property=csp-nonce]");
          return { nonce: "nonce" };
        },
        createElement(tag) { return { tag }; },
        head: { append(link) { files.push(link); } }
      }
    });
    return files;
  }
  assert.deepEqual(links("/shop/fr/about"), ["title", "footer"].map(name => ({
    tag: "link", href: "/shop/" + name + ".js", rel: "modulepreload", crossOrigin: "", nonce: "nonce"
  })));
  assert.equal(links("/shop/en")[0].href, "/shop/en.js");
  for (const path of ["/fr", "/shop/", "/shop/en-US", "/shop/constructor", "/shop/__proto__"]) {
    assert.deepEqual(links(path), []);
  }
  assert.doesNotMatch(hint({ ...config, base: "/</script>/" })[0].children, /<\/script>/i);
});

test("preload is opt-in and skips development, SSR and unsupported asset URLs", () => {
  assert.equal(linguini().transformIndexHtml, undefined);
  assert.throws(() => linguini({ preloadLocale: true }), /preloadLocale/);
  assert.equal(hint(config, {}), undefined);
  for (const override of [
    { base: "./" }, { base: "https://cdn.invalid/" }, { base: "//cdn.invalid/" },
    { build: { ssr: true } }, { build: { modulePreload: false } },
    { experimental: { renderBuiltUrl() {} } }
  ]) assert.equal(hint({ ...config, ...override }), undefined);
});
