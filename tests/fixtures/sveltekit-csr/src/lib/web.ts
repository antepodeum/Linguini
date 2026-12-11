import {createWebRouting} from '@antepodeum/linguini-web';
import * as locale from './generated/linguini/locale.js';

export const policy = {
  routing:{localePrefix:'always'},
} as const;
export const web = createWebRouting(locale,policy);
