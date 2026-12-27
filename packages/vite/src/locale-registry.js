// Shared by the client chunks. The caches and loader lifetime belong to one scope.
export function createLocaleRegistry(loaders, getCurrentLocale, base, valid, observe) {
  const initial = getCurrentLocale();
  const fallback = loaders[initial] ? initial : base;
  const prepared = new Map();
  const pending = new Map();

  async function fetchMessages(locale, loader) {
    const module = await loader();
    const messages = module?.messages ?? module?.default;
    if (!valid(messages)) {
      throw new Error(`Linguini locale module for ${locale} does not export messages`);
    }
    prepared.set(locale, messages);
    return messages;
  }

  function load(locale) {
    if (prepared.has(locale)) return Promise.resolve(prepared.get(locale));
    const loader = loaders[locale];
    if (!loader) return Promise.resolve();
    let task = pending.get(locale);
    if (!task) {
      task = fetchMessages(locale, loader).finally(() => pending.delete(locale));
      pending.set(locale, task);
    }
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

  return { load, getLocaleMessage, ready: load(fallback) };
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
