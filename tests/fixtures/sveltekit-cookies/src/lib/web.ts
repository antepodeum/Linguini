import {createWebLocaleI18n,cookieLocale,pathLocale} from '@antepodeum/linguini-web';
import * as locale from './generated/linguini/locale.js';
export const web=createWebLocaleI18n(locale,{
  routing:{localePrefix:'always'},
  locale:{sources:[cookieLocale({name:'LANG',path:'/',httpOnly:true,secure:'auto',sameSite:'strict',maxAge:123}),pathLocale()]},
  routes:{exclude:['/excluded']},
});
