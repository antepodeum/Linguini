// Shared by the client chunks. The caches and loader lifetime belong to one scope.
export function createLocaleRegistry(loaders, getCurrentLocale, base, valid, observe) {
  const initial = getCurrentLocale();
  const fallback = loaders[initial] ? initial : base;
  const prepared = new Map();
  let pending;

  async function fetchMessages(locale, loader) {
    const module = await loader();
    const messages = module?.messages ?? module?.default;
    if (!valid(messages)) {
      throw new Error(`Linguini locale module for ${locale} does not export messages`);
    }
    prepared.set(locale, messages);
  }

  // Registered loaders signal readiness. Reads use the prepared messages directly.
  function load(locale) {
    if (prepared.has(locale)) return;
    const loader = loaders[locale];
    if (!loader) return;
    const request = pending?.get(locale);
    if (request) return request;
    const task = fetchMessages(locale, loader);
    (pending ??= new Map()).set(locale, task);
    function release() {
      pending.delete(locale);
      if (!pending.size) pending = undefined;
    }
    task.then(release, release);
    return task;
  }

  function getLocaleMessage(key) {
    const locale = getCurrentLocale();
    const selected = prepared.get(locale);
    if (selected) return selected[key] ?? prepared.get(fallback)?.[key];
    const original = prepared.get(fallback)?.[key];
    // Reusing an already imported component skips its module's initial await.
    // It may have missed a language change while its loader was detached.
    if (!observe || !loaders[locale]) return original;
    observe(load(locale));
    return typeof original === "function" ? pendingText : "";
  }

  // An import alone does not mean that a component will be rendered.
  return { load, getLocaleMessage, get ready() { return load(fallback); } };
}

function pendingText() {
  return "";
}

// A cached import skips module evaluation. Recheck the language before the
// component initializes, including switches that race the pending loaders.
export async function prepareComponent(component, current, ...loaders) {
  let locale;
  do {
    locale = current();
    if (loaders.length === 1) await loaders[0](locale);
    else await Promise.all(loaders.map(load => load(locale)));
  } while (locale !== current());
  return component;
}

// Components in a group can mount and unmount independently.
export function scopedLoader(register, load) {
  let references = 0;
  let unsubscribe;

  function acquireLocaleLoader() {
    if (++references === 1) unsubscribe = register(load);
    let released = false;
    return () => {
      if (released) return;
      released = true;
      if (--references === 0) dispose();
    };
  }

  function dispose() {
    unsubscribe?.();
    unsubscribe = undefined;
  }

  return { acquireLocaleLoader, dispose };
}
