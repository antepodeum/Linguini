type Session = ReturnType<typeof createPageSession<typeof locales[number]>>;

export async function pageStore(path: string, previous?: Session) {
  const code = path.split("/")[1];
  const locale = isLocale(code) ? code : baseLocale;
  const session = createPageSession(source);
  const prepare = previous?.prepareLinguini ?? source.prepareLinguini;
  await prepare(locale);
  return { ...createLocaleStore(session, locale), session };
}
