export function readHeader(headers: unknown, name: string): string | undefined {
    if (!headers)
        return undefined;
    const getter = (headers as {
        get?: (header: string) => string | null | undefined;
    }).get;
    if (typeof getter !== "function")
        return undefined;
    try {
        return getter.call(headers, name) ?? undefined;
    }
    catch {
        return undefined;
    }
}
