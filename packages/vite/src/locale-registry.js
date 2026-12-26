// Shared by the client chunks. The caches and loader lifetime belong to one scope.
export function createLocaleRegistry(loaders, getCurrentLocale, base, valid) {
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
    const selected = prepared.get(getCurrentLocale())?.[key];
    return selected === undefined ? prepared.get(fallback)?.[key] : selected;
  }

  return { load, getLocaleMessage, ready: load(fallback) };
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
