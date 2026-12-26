/** Preserve the load contract when all bindings are already in the application. */
export function createClientLoad() {
  return async <Data>({data}: {data: Data}): Promise<Data> => data;
}
