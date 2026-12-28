import path from "node:path";

// A catalog can be statically referenced by a router without being needed on
// the initial page. Only the application's declared layout catalogs are safe.
export function layoutCatalogs(preload) {
  if (preload === undefined || preload === "path") return;
  if (preload?.from !== "path" || !Array.isArray(preload.catalogs) ||
      !preload.catalogs.every(name => typeof name === "string" && /^[\w-]+$/.test(name))) {
    throw new TypeError('preloadLocale must be "path" or { from: "path", catalogs: string[] }');
  }
  return new Set(preload.catalogs.map(name => name + ".js"));
}

export function catalogLocale(root, catalogs, id) {
  if (!id || !path.isAbsolute(id)) return;
  const parts = path.relative(path.join(root, "locales"), id).split(path.sep);
  if (parts.length === 2 && parts[0] !== ".." && catalogs.has(parts[1])) return parts[0];
}

// Only traverse static imports. Following a lazy page would preload its catalog
// on every visit, even when the router never mounts that page.
export function localePreload({ chunk, bundle }, config, localeOf) {
  const base = config.base;
  if (!chunk || !bundle || config.build.ssr || config.build.modulePreload === false ||
      config.experimental?.renderBuiltUrl ||
      !base.startsWith("/") || base.startsWith("//")) return;

  const entries = new Set([chunk]);
  for (const entry of entries) {
    for (const file of entry.imports) {
      if (bundle[file]?.type === "chunk") entries.add(bundle[file]);
    }
  }
  const files = new Map();
  for (const entry of entries) {
    for (const file of entry.dynamicImports) {
      const locale = localeOf(bundle[file]?.facadeModuleId);
      if (!locale) continue;
      if (!files.has(locale)) files.set(locale, new Set());
      files.get(locale).add(file);
    }
  }
  if (!files.size) return;

  // Browsers need not follow modulepreload imports. Start required helpers
  // alongside the selected translations, skipping the entry's own imports.
  for (const names of files.values()) {
    for (const name of names) {
      for (const dependency of bundle[name].imports) {
        const target = bundle[dependency];
        if (target?.type === "chunk" && !entries.has(target)) names.add(dependency);
      }
    }
  }
  const urls = Object.fromEntries(Array.from(files, ([locale, names]) => [locale, [...names].map(name => base + name)]));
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
