import {createHandle,getPagePayload} from '@antepodeum/linguini-sveltekit/server';
import {createWebLocaleI18n,pathLocale} from '@antepodeum/linguini-web';
import * as locale from '$lib/generated/linguini/locale.js';
import {policy} from '$lib/web.js';

const web=createWebLocaleI18n(locale,{
  ...policy,
  locale:{sources:[pathLocale()]},
});
export const handle = createHandle(web,{getPagePayload});
