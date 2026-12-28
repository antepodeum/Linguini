// This browser entry mounts a single React root.
export const session = createPageSession(source);

export async function pageStore(path: string) {
  const code = path.split("/")[1];
  const locale = isLocale(code) ? code : baseLocale;
  await source.prepareLinguini(locale);
  return createLocaleStore(session, locale);
}
