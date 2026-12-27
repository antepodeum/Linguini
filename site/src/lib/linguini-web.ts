import { createWebRouting } from '@antepodeum/linguini-web';
import * as locale from '$linguini/locale.js';
import { linguiniPolicy } from './linguini-policy.js';

export const web = createWebRouting(locale, linguiniPolicy, { base: import.meta.env.LINGUINI_BASE_PATH });
