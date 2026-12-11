import type {Handle} from '@sveltejs/kit';
import {createHandle} from '@antepodeum/linguini-sveltekit/server';
import {createWebLocaleI18n,pathLocale,cookieLocale} from '@antepodeum/linguini-web';
import * as locale from '$lib/generated/linguini/locale.js';
import {policy} from '$lib/web.js';

const web=createWebLocaleI18n(locale,{
  ...policy,
  locale:{sources:[cookieLocale({name:'LANG',path:'/',httpOnly:true,secure:'auto',sameSite:'strict',maxAge:123}),pathLocale()]},
});
const options={switchRoute:{path:'/locale/{locale}'}};
const localized=createHandle(web,options);
const readOnly=createHandle(web,{...options,persistCookie:false});
export const handle:Handle=({event,resolve})=>{
  const override=event.request.headers.get('x-cookie-locale');
  if(override==='delete') event.cookies.delete('LANG',{path:'/'});
  else if(override) event.cookies.set('LANG',override,{path:'/'});
  if(event.request.headers.has('x-session-cookie')) event.cookies.set('session','retained',{path:'/'});
  const handle=event.request.headers.has('x-cookie-read-only')?readOnly:localized;
  return handle({event,resolve:(event,options)=>{
    event.setHeaders({'x-cookie-during-render':event.cookies.get('LANG')??'missing'});
    return resolve(event,options);
  }});
};
