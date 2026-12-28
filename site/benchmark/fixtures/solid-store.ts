// Only a locale change keeps the same mounted components.
export async function routeStore(path: string, { value }: { value?: { route: string; session: Session } }) {
  const route = path.replace(/^\/[^/]+/, "");
  const store = await pageStore(path, value?.route === route ? value.session : undefined);
  return { ...store, route };
}
