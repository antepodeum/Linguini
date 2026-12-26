import { base } from '$app/paths';
import { createWebRouting } from '@antepodeum/linguini-web';
import * as locale from '$linguini/locale.js';
import { linguiniPolicy } from './linguini-policy.js';

export const web = createWebRouting(locale, linguiniPolicy, { base });
