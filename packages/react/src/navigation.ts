export type Navigation<Locale extends string> = {
  locale: Locale;
  setLocale(locale: Locale): void | Promise<void>;
};

type Load<Locale> = (locale: Locale) => Promise<unknown>;

/** Each live router boundary owns its subscriptions and latest switch. */
export function pageNavigation<Locale extends string, Messages>(
  current: Navigation<Locale> & { l: Messages },
) {
  const pages = new Set<Load<Locale>>();
  let generation = 0;

  function mount(load: Load<Locale>) {
    pages.add(load);
    return () => { pages.delete(load); };
  }

  function cancel() {
    generation++;
  }

  async function setLocale(next: Locale) {
    const change = ++generation;
    if (next === current.locale) return;
    await Promise.all(Array.from(pages, load => load(next)));
    if (change === generation) await current.setLocale(next);
  }

  return { mount, cancel, current: { ...current, setLocale } };
}
