import { readHeader } from './headers.js';

export function inputFromRequest(request: Request, input: Record<string, unknown> = {}): Record<string, unknown> {
    const requestInput: Record<string, unknown> = { ...input };
    requestInput.url ??= request.url;
    requestInput.currentUrl ??= requestInput.url;
    let originalHeaders: Headers | undefined;
    if (requestInput.headers == null) {
        originalHeaders = request.headers;
        requestInput.headers = originalHeaders;
    }
    if (requestInput.cookie == null && typeof requestInput.getCookie !== 'function') {
        const cookie = readHeader(requestInput.headers, 'cookie');
        if (cookie !== undefined) requestInput.cookie = cookie;
        else {
            originalHeaders ??= request.headers;
            requestInput.cookie = requestInput.headers === originalHeaders
                ? undefined : readHeader(originalHeaders, 'cookie');
        }
    }
    return requestInput;
}
