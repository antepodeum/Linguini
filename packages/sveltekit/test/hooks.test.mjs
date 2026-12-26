import assert from 'node:assert/strict';
import test from 'node:test';
import {createWebLocaleI18n,pathLocale,cookieLocale,localStorageLocale} from '@antepodeum/linguini-web';
import {isRedirect} from '@sveltejs/kit';
import {createI18n,createReroute} from '../dist/index.js';
import {createHandle,createLoad,createServer} from '../dist/server.js';

const runtime = {locales:['en','fr','ar'],baseLocale:'en',getTextDirection:locale=>locale==='ar'?'rtl':'ltr',
  get createLinguini(){throw Error('Hooks must not read message catalogs');},
  get prepareLinguini(){throw Error('Hooks must not read message preparation');},
};
const environment = {base:'/app',origin:'https://example.test'};
function event(path, headers={}) {
  const url = new URL(path,environment.origin);
  const request=new Request(url,{headers});
  const values=new Map((request.headers.get('cookie')??'').split(';').filter(Boolean).map(part=>{const [name,...value]=part.trim().split('=');return [name,decodeURIComponent(value.join('='))];}));
  const cookieWrites=[];
  const cookies={get:name=>values.get(name),set(name,value,options){values.set(name,value);cookieWrites.push({name,value,options});},delete(name){values.delete(name);}};
  return {url,request,locals:{},cookies,cookieWrites};
}
async function expectRedirect(task,status,location) {
  await assert.rejects(task,error=>{assert.ok(isRedirect(error));assert.equal(error.status,status);assert.equal(error.location,location);return true;});
}

test('hooks retain request-local metadata across concurrent rendering without message or browser access', async () => {
  const web = createWebLocaleI18n(runtime,{routing:{localePrefix:'always'},locale:{sources:[pathLocale()]}},environment);
  const handle = createHandle(web);
  const events = [event('/app/fr/page'),event('/app/ar/page')];
  const responses = await Promise.all(events.map(event => handle({event,async resolve(request,{transformPageChunk}) {
    await new Promise(resolve=>setTimeout(resolve,request.locals.linguini.locale==='fr'?5:1));
    const html = '<html lang="%linguini.lang%" dir="%linguini.dir%">%linguini.locale%</html>';
    let rendered='';
    for(let index=0;index<html.length;index++) rendered+=transformPageChunk({html:html[index],done:index===html.length-1});
    return new Response(rendered);
  }})));
  assert.equal(await responses[0].text(),'<html lang="fr" dir="ltr">fr</html>');
  assert.equal(await responses[1].text(),'<html lang="ar" dir="rtl">ar</html>');
  const load=createLoad();
  assert.equal(load(events[0]).linguini.locale,'fr');
  assert.equal(load(events[1]).linguini.locale,'ar');
  assert.deepEqual(Object.keys(JSON.parse(JSON.stringify(load(events[0]).linguini))).sort(),['baseLocale','direction','htmlAttrs','lang','locale','locales']);
  assert.equal(load({locals:{}}).linguini,undefined);
  const reroute=createReroute(web);
  assert.equal(reroute(events[0]),'/app/page');
});

test('application hook configuration uses Kit cookies for redirects, exclusions, and persistence', async () => {
  const web=createWebLocaleI18n(runtime,{routing:{localePrefix:'always'},locale:{sources:[cookieLocale({name:'LANG',httpOnly:true})]},routes:{exclude:['/api/**']}},environment);
  assert.doesNotThrow(()=>createHandle(web,{persistCookie:true}));
  assert.throws(()=>createHandle(web,{persistCookie(){}}),/must be a boolean/);
  let resolved=0;
  const resolve=async()=>{resolved++;return new Response('normal');};
  const handle=createHandle(web);
  const request=event('/app/page',{cookie:'LANG=fr'});
  await expectRedirect(handle({event:request,resolve}),307,'/app/fr/page');
  assert.equal(request.cookieWrites.length,1);
  assert.equal(request.cookieWrites[0].value,'fr');
  assert.equal(request.cookieWrites[0].options.httpOnly,true);
  assert.equal(request.cookieWrites[0].options.path,'/app');
  assert.equal(resolved,0);
  const excluded=event('/api/health');
  assert.equal(await (await handle({event:excluded,resolve})).text(),'normal');
  assert.equal(excluded.locals.linguini,undefined);
  assert.deepEqual(excluded.cookieWrites,[]);
  const pathless=createWebLocaleI18n(runtime,{routing:{localePrefix:'never'},locale:{sources:[cookieLocale({name:'LANG'})]}},environment);
  const immutable=await fetch('data:text/plain,streamed');
  const rendered=event('/app/page',{cookie:'LANG=ar'});
  const response=await createHandle(pathless)({event:rendered,resolve:async()=>immutable});
  assert.equal(response,immutable);
  assert.equal(await response.text(),'streamed');
  assert.equal(rendered.cookieWrites[0].value,'ar');
  const untouched=new Response('plain'),off=event('/app/page');
  assert.equal(await createHandle(pathless,{persistCookie:false})({event:off,resolve:async()=>untouched}),untouched);
  assert.deepEqual(off.cookieWrites,[]);
});

test('server switching uses the shared route policy and Kit redirects/cookies', async () => {
  assert.throws(()=>createHandle(createWebLocaleI18n(runtime,{locale:{sources:[localStorageLocale()]}})),/server-readable/);
  const web=createWebLocaleI18n(runtime,{routing:{localePrefix:'never'},locale:{sources:[cookieLocale({name:'LANG'})]}},environment);
  const handle=createHandle(web,{switchRoute:{path:'/locale/{locale}'},persistCookie:false});
  const request=event('/app/locale/fr?return=/app/page');
  await expectRedirect(handle({event:request,resolve(){throw Error('switch must bypass rendering');}}),303,'/app/page');
  assert.equal(request.cookieWrites.length,1);
  assert.equal(request.cookieWrites[0].value,'fr');
});

test('Kit leaves excluded switch destinations unprefixed', async () => {
  const web=createWebLocaleI18n(runtime,{
    routing:{localePrefix:'always'},locale:{sources:[pathLocale(),cookieLocale()]},
    routes:{exclude:['/app/api/**']},
  },environment);
  const handle=createHandle(web,{switchRoute:{path:'/locale/{locale}'}});
  const request=event('/app/locale/fr?return='+encodeURIComponent('/app/api/items?q=1#item'));
  await expectRedirect(handle({event:request,resolve(){throw Error('unexpected render');}}),303,'/app/api/items?q=1#item');
  assert.equal(request.cookieWrites[0].value,'fr');
});

test('Kit cookie state precedes raw request headers and is visible during rendering', async () => {
  const web=createWebLocaleI18n(runtime,{routing:{localePrefix:'never'},locale:{sources:[cookieLocale({name:'LANG'})]}},environment);
  const request=event('/app/page',{cookie:'LANG=en'});
  request.cookies.set('LANG','fr',{path:'/app'});
  const response=await createHandle(web)({event:request,resolve:async event=>{
    assert.equal(event.locals.linguini.locale,'fr');
    assert.equal(event.cookies.get('LANG'),'fr');
    assert.equal(event.cookieWrites.at(-1).value,'fr');
    return new Response('rendered');
  }});
  assert.equal(await response.text(),'rendered');
  const deleted=event('/app/page',{cookie:'LANG=fr'});
  deleted.cookies.delete('LANG');
  await createHandle(web)({event:deleted,resolve:async event=>{assert.equal(event.locals.linguini.locale,'en');return new Response('default');}});
  const failure=new Error('Kit cookie write failed');
  request.cookies.set=()=>{throw failure;};
  await assert.rejects(createHandle(web)({event:request,resolve(){throw Error('write must precede resolve');}}),error=>error===failure);
});

test('localized canonical URLs leave trailing-slash normalization to SvelteKit', async () => {
  const web = createWebLocaleI18n(runtime, {routing:{localePrefix:'always'}, locale:{sources:[pathLocale()]}}, environment);
  const handle = createHandle(web);
  for (const path of ['/app/fr/', '/app/fr/shop/', '/app/fr/shop', '/app/fr/shop/?q=1']) {
    let rendered = false;
    const response = await handle({event:event(path), resolve:async () => {rendered = true; return new Response('rendered');}});
    assert.equal(rendered, true, path);
    assert.equal(response.status, 200, path);
  }
  for (const suffix of ['', '/']) {
    const request = event(`/app/shop${suffix}?q=1`);
    await expectRedirect(handle({
      event:request,resolve:async()=>{throw Error('missing prefix must redirect');}
    }),307,`/app/en/shop${suffix}?q=1`);
  }
});

test('canonical redirects use the actual request origin without a configured origin', async () => {
  const web=createWebLocaleI18n(runtime,{routing:{localePrefix:'always'},locale:{sources:[cookieLocale({name:'LANG'})]}});
  await expectRedirect(createHandle(web)({event:event('/page',{cookie:'LANG=fr'}),resolve(){throw Error('must redirect');}}),307,'/fr/page');
});

test('a failed page payload selection prevents SSR from resolving the route', async () => {
  const web = createWebLocaleI18n(runtime,{routing:{localePrefix:'always'},locale:{sources:[pathLocale()]}},environment);
  const failure = new Error('page payload selection failed');
  const handle = createHandle(web,{async getPagePayload() { throw failure; }});
  const request = {...event('/app/fr/page'),route:{id:'/page'},isDataRequest:false};
  await assert.rejects(handle({event:request,resolve() {
    assert.fail('route resolved after its payload selection failed');
  }}), error => error === failure);
});

test('page payload selection is request-local metadata and navigation data does not add HTML preloads', async () => {
  const web = createWebLocaleI18n(runtime,{routing:{localePrefix:'always'},locale:{sources:[pathLocale()]}},environment);
  const selected = [];
  const getPagePayload = async input => {
    selected.push(input);
    return {url:`/app/_app/immutable/assets/linguini/page/${input.locale}.js`};
  };
  const handle = createHandle(web,{getPagePayload});
  for (const isDataRequest of [false,true]) {
    const request = {...event('/app/fr/page'),route:{id:'/page'},isDataRequest};
    const response = await handle({event:request,resolve:async (event,{transformPageChunk}) => {
      const load = createLoad({getPagePayload});
      const data = await load(event);
      assert.deepEqual(data.linguini.payload,{url:'/app/_app/immutable/assets/linguini/page/fr.js'});
      return new Response(transformPageChunk({html:'<head><link rel="modulepreload" href="/app/_app/immutable/entry/start.js"></head>',done:true}));
    }});
    const html = await response.text();
    assert.equal(html.includes('/linguini/page/fr.js'),!isDataRequest);
    assert.doesNotMatch(html,/\/en\.js|\/ar\.js/);
  }
  assert.deepEqual(selected,[
    {routeId:'/page',locale:'fr'},
    {routeId:'/page',locale:'fr'},
  ], 'handle and load share one selection per request');
});

test('minimal setup uses paths and shares one selection per server request', async () => {
  const {web, reroute} = createI18n(runtime);
  assert.deepEqual(web.options.locale.sources, ['path']);
  assert.equal(reroute(event('/fr/cart')), '/cart');
  const selected = [];
  const {handle, load} = createServer(web, {
    async getPagePayload({locale}) {
      selected.push(locale);
      return {url: '/' + locale + '.js'};
    },
  });
  await Promise.all(['fr', 'ar'].map(async locale => {
    const request = {...event('/' + locale + '/cart'), route: {id: '/cart'}};
    await handle({event: request, resolve: async event => {
      const {linguini} = await load(event);
      assert.equal(linguini.locale, locale);
      assert.equal(linguini.payload.url, '/' + locale + '.js');
      return new Response();
    }});
    assert.deepEqual(request.cookieWrites, []);
  }));
  assert.deepEqual(selected.sort(), ['ar', 'fr']);
});

test('explicit locale policy replaces the path default', () => {
  const {web} = createI18n(runtime, {
    routing: {localePrefix: 'never'},
    locale: {sources: [cookieLocale()]},
  }, environment);
  assert.deepEqual(web.options.locale.sources, ['cookie']);
  assert.equal(web.options.environment.base, '/app');
});
