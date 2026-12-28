import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { build } from "vite";
import { localePreload } from "../src/locale-preload.js";
import { linguini } from "../src/index.js";

const config = { base: "/shop/", build: {}, html: { cspNonce: "fixture" } };
const entry = { type: "chunk", imports: ["layout"], dynamicImports: ["lazy", "title.js", "external"] };
const bundle = {
  entry,
  layout: { type: "chunk", imports: ["entry"], dynamicImports: ["title.js", "footer.js", "en.js"] },
  lazy: { type: "chunk", imports: [], dynamicImports: ["hidden.js"] },
  "title.js": { facadeModuleId: "fr", imports: ["layout", "helper.js"] },
  "footer.js": { facadeModuleId: "fr", imports: ["helper.js", "external"] },
  "helper.js": { type: "chunk", imports: ["digits.js"], dynamicImports: ["hidden.js"] },
  "digits.js": { type: "chunk", imports: ["helper.js"] },
  "en.js": { facadeModuleId: "en", imports: [] },
  "hidden.js": { facadeModuleId: "fr", imports: [] }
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
  assert.deepEqual(links("/shop/fr/about"), ["title", "footer", "helper", "digits"].map(name => ({
    tag: "link", href: "/shop/" + name + ".js", rel: "modulepreload", crossOrigin: "", nonce: "nonce"
  })));
  assert.deepEqual(links("/shop/en").map(link => link.href), ["/shop/en.js"]);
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

test("a layout hint selects only named catalogs reachable from this HTML entry", async t => {
  for (const catalogs of ["header", ["../header"], ["", "footer"], [42]]) {
    assert.throws(() => linguini({ preloadLocale: { from: "path", catalogs } }), /preloadLocale/);
  }
  const root = await mkdtemp(path.join(tmpdir(), "linguini-layout-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  async function put(file, content) {
    const target = path.join(root, file);
    await mkdir(path.dirname(target), { recursive: true });
    await writeFile(target, content);
  }
  await put("linguini.toml", '[project]\nname = "test"\ndefault_locale = "en"\nlocales = ["en", "pt-BR"]\n[targets.ts]\nout = "out"\n');
  await put("index.html", '<head></head><body><script type="module" src="/main.js"></script></body>');
  await put("main.js", `import header from "./out/catalogs/header.js";
import optional from "./out/catalogs/optional.js";
window.load = { header, optional, cart: () => import("./cart.js"), other: () => import("./outside/locales/en/header.js") };`);
  await put("cart.js", 'export { default } from "./out/catalogs/cart.js";');
  await put("outside/locales/en/header.js", 'export default "unrelated";');
  for (const name of ["header", "optional", "cart"]) {
    const entries = [];
    for (const locale of ["en", "pt-BR"]) {
      await put(`out/locales/${locale}/${name}.js`, `export default "${locale}-${name}";`);
      entries.push(`"${locale}": () => import("../locales/${locale}/${name}.js")`);
    }
    await put("out/catalogs/" + name + ".js", "export default {" + entries.join(",") + "};");
  }
  const { output } = await build({
    root, configFile: false, base: "/shop/", logLevel: "silent",
    plugins: [linguini({ buildOnStart: false, preloadLocale: { from: "path", catalogs: ["header", "cart"] } })],
    build: { write: false },
  });
  const html = output.find(asset => asset.fileName === "index.html").source;
  const script = html.match(/<script[^>]*>(if\(location\.pathname[^]*?)<\/script>/)?.[1];
  assert.ok(script, html);
  for (const locale of ["en", "pt-BR", "pt"]) {
    const files = [];
    runInNewContext(script, {
      location: { pathname: "/shop/" + locale + "/products" },
      document: { createElement: () => ({}), head: { append: link => files.push(link.href) } },
    });
    if (locale === "pt") assert.deepEqual(files, []);
    else {
      const expected = output.find(chunk => chunk.facadeModuleId?.endsWith("/out/locales/" + locale + "/header.js"));
      assert.deepEqual(files, ["/shop/" + expected.fileName]);
    }
  }
});
