// Only traverse static imports. Following a lazy page would preload its catalog
// on every visit, even when the router never mounts that page.
export function localePreload({ chunk, bundle }, config, localeOf) {
  const base = config.base;
  if (!chunk || !bundle || config.build.ssr || config.build.modulePreload === false ||
      config.experimental?.renderBuiltUrl ||
      !base.startsWith("/") || base.startsWith("//")) return;

  const entries = new Set([chunk]);
  const files = new Map();
  for (const entry of entries) {
    for (const file of entry.imports) {
      if (bundle[file]?.type === "chunk") entries.add(bundle[file]);
    }
    for (const file of entry.dynamicImports) {
      const locale = localeOf(bundle[file]?.facadeModuleId);
      if (!locale) continue;
      if (!files.has(locale)) files.set(locale, new Set());
      files.get(locale).add(base + file);
    }
  }
  if (!files.size) return;

  const urls = Object.fromEntries(Array.from(files, ([locale, names]) => [locale, [...names]]));
  const script = [
    `if(location.pathname.startsWith(${JSON.stringify(base)})){`,
    `const locale=location.pathname.slice(${base.length}).split("/",1)[0];`,
    `const files={__proto__:null,...${JSON.stringify(urls)}}[locale];`,
    'if(files)for(const href of files){',
    'const link=document.createElement("link");',
    'link.rel="modulepreload";link.crossOrigin="";link.href=href;',
    config.html?.cspNonce ? 'link.nonce=document.querySelector("meta[property=csp-nonce]")?.nonce||"";' : '',
    'document.head.append(link)}}'
  ].join("");
  // Keep authored metadata and startup scripts first. An async module can start
  // the request while Vite's stylesheet and the entry graph are still loading.
  return [{
    tag: "script",
    attrs: { type: "module", async: true },
    injectTo: "head",
    children: script.replaceAll("<", "\\u003c")
  }];
}
