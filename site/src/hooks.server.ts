import { createHandle, getPagePayload } from '@antepodeum/linguini-sveltekit/server';
import { persistLocaleCookie } from '@antepodeum/linguini-web/server';
import { web } from '$lib/server/linguini.js';

export const handle = createHandle(web,{getPagePayload,persistCookie:persistLocaleCookie});
