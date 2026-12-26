import { createLoad, getPagePayload } from '@antepodeum/linguini-sveltekit/server';
import type { Locale } from '$linguini/locale.js';

export const load = createLoad<Locale>({getPagePayload});
