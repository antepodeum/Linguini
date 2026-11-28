import {createWebLocaleI18n,pathLocale} from '@antepodeum/linguini-web';
import * as locale from './generated/linguini/locale.js';
export const web = createWebLocaleI18n(locale,{routing:{localePrefix:'always'},locale:{sources:[pathLocale()]}});
