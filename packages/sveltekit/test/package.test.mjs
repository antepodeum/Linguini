import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createRequire} from 'node:module';
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import path from 'node:path';
import test from 'node:test';
import {fileURLToPath} from 'node:url';
import {runPnpm} from '../../scripts/pnpm-command.mjs';

function pnpm(args,cwd) {
  const result=runPnpm(args,cwd);
  assert.equal(result.status,0,result.stderr+result.stdout);
  return result.stdout;
}

test('published runtime packages preserve strict TypeScript, declarations/maps, and metadata-only hooks', context=>{
  const root=mkdtempSync(path.join(tmpdir(),'linguini-runtime-packages-'));
  context.after(()=>rmSync(root,{recursive:true,force:true}));
  const packageRoot=fileURLToPath(new URL('../',import.meta.url));
  const webRoot=fileURLToPath(new URL('../../web/',import.meta.url));
  const store=pnpm(['store','path'],packageRoot).trim();
  const hostRequire=createRequire(path.join(packageRoot,'package.json'));
  const viteRequire=createRequire(hostRequire.resolve('vite/package.json'));
  const postcssVersion=viteRequire('postcss/package.json').version;
  const web=path.join(root,'web.tgz'),kit=path.join(root,'kit.tgz'),svelte=path.join(root,'svelte.tgz');
  pnpm(['pack','--out',svelte],fileURLToPath(new URL('../../svelte/',import.meta.url)));
  pnpm(['pack','--out',web],webRoot);
  pnpm(['pack','--out',kit],packageRoot);
  const consumer=path.join(root,'consumer');mkdirSync(consumer);
  writeFileSync(path.join(consumer,'package.json'),JSON.stringify({type:'module',private:true,dependencies:{
    '@antepodeum/linguini-sveltekit':`file:${kit.replaceAll('\\','/')}`,
    '@antepodeum/linguini-svelte':`file:${svelte.replaceAll('\\','/')}`,
    '@antepodeum/linguini-web':`file:${web.replaceAll('\\','/')}`,
    vite:'8.0.13','@sveltejs/vite-plugin-svelte':'7.1.2','@sveltejs/kit':'2.60.1',svelte:'5.55.8',typescript:'6.0.3','@types/node':'24.12.4',
  }}));
  writeFileSync(path.join(consumer,'pnpm-workspace.yaml'),`overrides:\n  postcss: ${postcssVersion}\n  '@antepodeum/linguini-web': ${JSON.stringify(`file:${web.replaceAll('\\','/')}`)}\n  '@antepodeum/linguini-svelte': ${JSON.stringify(`file:${svelte.replaceAll('\\','/')}`)}\n`);
  pnpm(['install','--prefer-offline','--ignore-scripts','--store-dir',store],consumer);
  writeFileSync(path.join(consumer,'tsconfig.json'),JSON.stringify({compilerOptions:{strict:true,allowJs:false,skipLibCheck:false,module:'NodeNext',moduleResolution:'NodeNext',target:'ES2022',outDir:'output',types:['node','@sveltejs/kit']},include:['consumer.ts']}));
  writeFileSync(path.join(consumer,'consumer.ts'),`
import {createWebI18n,createWebRouting,createWebLocaleI18n,pathLocale,cookieLocale,requestLanguage,serializeLocaleCookie,alternateLinks,createLocaleRequestContext,shouldLocalizeHref,shouldLocalizeLink,localizeHrefAttribute,localizeLinkHref} from '@antepodeum/linguini-web';
import {persistLocaleCookie,createLocaleSwitchHandler} from '@antepodeum/linguini-web/server';
import {browserCookiePersistence,createLocaleControl,createLocaleControlWithNavigation,createLocaleControlWithTransports} from '@antepodeum/linguini-web/client';
import type {createLinguiniRune,createLocaleState} from '@antepodeum/linguini-svelte';
import type {createControls,createControlsWithPersistence} from '@antepodeum/linguini-sveltekit/client';
import {createReroute} from '@antepodeum/linguini-sveltekit';
import {createHandle,createLoad} from '@antepodeum/linguini-sveltekit/server';
import type {Handle,Reroute,ServerLoad} from '@sveltejs/kit';
declare global { namespace App { interface PageState { activeTab:'shop'|'account'; } } }
const metadata={locales:['en','fr'] as const,baseLocale:'en' as const,
  get createLinguini():never {throw Error('metadata read a catalog factory');},
  get prepareLinguini():never {throw Error('metadata read message preparation');}};
const web=createWebLocaleI18n(metadata,{locale:{sources:[pathLocale(),cookieLocale({name:'LANG'})]}});
const routing=createWebRouting(metadata,{routing:{localePrefix:'except-default'}});
// @ts-expect-error Request locale sources need the resolving adapter.
void (()=>createWebRouting(metadata,{locale:{sources:[pathLocale()]}}));
// @ts-expect-error Routing does not resolve a request.
void (()=>createHandle(routing));
// @ts-expect-error The locale set is still finite.
void (()=>routing.localizeHref('/','ar'));
const alternates=alternateLinks(routing,'/en/shop',{url:'https://example.test/en/shop'});
if (alternates[1].href!=='https://example.test/fr/shop') throw Error('alternate links failed');
// @ts-expect-error SEO is an explicit helper, not a metadata method.
void (()=>web.alternateLinks('/'));
const localeState={
  getCurrentLocale:()=>'en' as const,
  prepareLocale:async(locale:'en'|'fr')=>locale,
  setCurrentLocale:(locale:'en'|'fr')=>locale,
};
const controls=createLocaleControl(web,localeState,{browser:false});
void createLocaleControl(routing,localeState,{browser:false});
void browserCookiePersistence(routing);
const hostControls=createLocaleControlWithNavigation<'en'|'fr',{tab:'shop'|'account'}>(web,localeState,{
  browser:false,
  navigate(_href, options) {const tab:'shop'|'account'|undefined=options.state?.tab;void tab;},
});
void (()=>hostControls.setLocale('fr',{state:{tab:'shop'}}));
// @ts-expect-error Framework-owned controls require their navigation callback.
void (()=>createLocaleControlWithNavigation(web,localeState,{browser:false}));
// @ts-expect-error Framework-owned controls preserve custom navigation state.
void (()=>hostControls.setLocale('fr',{state:{tab:'wrong'}}));
const selectedControls=createLocaleControlWithTransports(web,localeState,{
  browser:false,
  navigate:()=>undefined,
  persistence:browserCookiePersistence(web),
});
void (()=>selectedControls.setLocale('fr'));
// @ts-expect-error Explicit transports require the host to supply browser availability.
void (()=>createLocaleControlWithTransports(web,localeState,{navigate:()=>undefined}));
void (()=>controls.setLocale('fr',{state:{custom:'host'}}));
// @ts-expect-error Framework-independent history state remains an object.
void (()=>controls.setLocale('fr',{state:1}));
// @ts-expect-error Browser controls omit unused SEO operations.
void (()=>controls.alternateLinks('/'));
function checkKitControls(controls:ReturnType<typeof createControls<'en'|'fr'>>) {
  void controls.setLocale('fr');
  void controls.setLocale('fr',{state:{activeTab:'shop'}});
  // @ts-expect-error Kit navigation must retain the application's PageState.
  void controls.setLocale('fr',{state:{activeTab:'wrong'}});
  // @ts-expect-error Required PageState fields cannot be omitted inside state.
  void controls.setLocale('fr',{state:{}});
  // @ts-expect-error Unknown PageState properties are rejected.
  void controls.setLocale('fr',{state:{activeTab:'shop',extra:true}});
  // @ts-expect-error Scroll policy stays a boolean after packaging.
  void controls.setLocale('fr',{noScroll:'yes'});
  // @ts-expect-error Framework controls inherit the explicit SEO boundary.
  void (()=>controls.alternateLinks('/'));
  // @ts-expect-error Framework controls omit optional link-safety methods.
  void (()=>controls.localizeLinkHref('/'));
}
void checkKitControls;
const checkSelectedKitControls: (controls: ReturnType<typeof createControlsWithPersistence<'en'|'fr'>>) => void = checkKitControls;
void checkSelectedKitControls;
async function checkSvelteProvider(state:ReturnType<typeof createLocaleState<'en'|'fr'>>,
  provider:ReturnType<typeof createLinguiniRune<'en'|'fr',{greet(name:string):string}>>) {
  const release=state.registerLocaleLoader(locale=>{const selected:'en'|'fr'=locale;void selected;});
  const locale:'en'|'fr'=await provider.setLocale('FR');
  const attributes:{lang:'en'|'fr';dir:'ltr'|'rtl'}=provider.htmlAttrs;
  const greeting:string=provider.l.greet('Ada');
  // @ts-expect-error Message calls keep their original parameter types.
  void provider.messages.greet(1);
  // @ts-expect-error A Svelte message provider omits web routing.
  void provider.localizeHref('/');
  release();
  return {locale,attributes,greeting};
}
void checkSvelteProvider;
const context=createLocaleRequestContext(web,'fr');
// @ts-expect-error Routing metadata omits optional link-safety methods.
void (()=>web.localizeLinkHref('/','fr'));
// @ts-expect-error Request metadata omits optional link-safety methods.
void (()=>context.shouldLocalizeHref('/'));
// @ts-expect-error Browser controls omit optional link-safety methods.
void (()=>controls.localizeHrefAttribute('/'));
if (!shouldLocalizeHref(web,'/shop') || !shouldLocalizeLink(web,'/shop',{})) throw Error('link safety failed');
if (localizeHrefAttribute(web,'/en/shop','fr') !== '/fr/shop') throw Error('attribute localization failed');

// @ts-expect-error Request contexts omit unused SEO operations.
void (()=>context.alternateLinks('/'));
if (!serializeLocaleCookie(web,'fr').startsWith('LANG=fr;')) throw Error('cookie serialization failed');
const response=new Response();
persistLocaleCookie(web,response,'fr');
if (!response.headers.get('set-cookie')?.startsWith('LANG=fr;')) throw Error('cookie persistence failed');
// @ts-expect-error Cookie serialization preserves finite locale typing.
void (()=>serializeLocaleCookie(web,'ar'));
// @ts-expect-error Cookie persistence preserves finite locale typing.
void (()=>persistLocaleCookie(web,response,'ar'));
// @ts-expect-error Persistence implementations are explicit helpers, not metadata methods.
void (()=>web.setLocaleCookie(response,'fr'));
if (localizeLinkHref(web,'/en/shop','fr',{download:false}) !== '/fr/shop') throw Error('combined link localization failed');
// @ts-expect-error Transformed hrefs require strings.
void (()=>localizeLinkHref(web,4,'fr'));
// @ts-expect-error Link ignore attributes require booleans.
void (()=>localizeLinkHref(web,'/','fr',{ignored:'yes'}));
// @ts-expect-error Link requests take a record as their context.
void (()=>localizeLinkHref(web,'/','fr',{},'input'));
// @ts-expect-error Combined links preserve finite locale typing.
void (()=>localizeLinkHref(web,'/','ar'));
// @ts-expect-error Plain-attribute helpers also preserve the web locale union.
void (()=>localizeHrefAttribute(web,'/','ar'));
// @ts-expect-error Link attributes remain typed in installed declarations.
void (()=>localizeLinkHref(web,'/','fr',{download:'yes'}));
const handle:Handle=createHandle(web,{switchRoute:{path:'/locale/{locale}'}});
void createHandle(web,{persistCookie:true});
void createHandle(web,{persistCookie:false});
// @ts-expect-error Cookie transport is owned by the Kit adapter.
void (()=>createHandle(web,{persistCookie:persistLocaleCookie}));
// @ts-expect-error Configure a route instead of wiring an HTTP handler.
void (()=>createHandle(web,{switchHandler:createLocaleSwitchHandler(web)}));
const reroute:Reroute=createReroute(web);
void createReroute(routing);
const serverLoad:ServerLoad=createLoad();
void serverLoad;
// @ts-expect-error Kit hooks require the resolve callback.
void (()=>handle({event:{}}));
// @ts-expect-error Kit reroutes receive the original URL.
void (()=>reroute({url:'https://example.test'}));

const load=createLoad<'en'|'fr'>();
const locale:'en'|'fr'|undefined=load({locals:{}}).linguini?.locale;
void load({locals:{},url:new URL('https://example.test/fr/page')});
// @ts-expect-error Forward the original URL object, not a pathname string.
void (()=>load({locals:{},url:'/fr/page'}));
// @ts-expect-error Locale types stay finite in installed declarations.
void (()=>web.localizeHref('/','ar'));
// @ts-expect-error Runtime resolver capabilities replace generator strings.
void (()=>createWebLocaleI18n(metadata,{locale:{sources:['path']}}));
// @ts-expect-error Cookie policy remains closed.
void (()=>cookieLocale({sameSite:'anything'}));
const requestWeb=createWebI18n({locales:['en','fr'] as const,baseLocale:'en' as const,createLinguini:(locale:'en'|'fr')=>({locale})},
  {locale:{sources:[cookieLocale({name:'LANG'}),requestLanguage()]}},{origin:'https://example.test'});
// @ts-expect-error Flat obsolete routing policy is rejected.
void (()=>createWebLocaleI18n(metadata,{prefixDefaultLocale:true}));
// @ts-expect-error Message context retains the declared factory result.
void (()=>requestWeb.createRequestContext('fr').messages.missing);
const request=new Request('https://example.test/',{headers:{cookie:'LANG=en','accept-language':'fr'}});
const getHeader=request.headers.get.bind(request.headers);
let rawCookieReads=0;
request.headers.get=name=>{if(name==='cookie')rawCookieReads++;return getHeader(name);};
const resolved=await requestWeb.resolveRequest(request,{getCookie:()=>undefined});
if(resolved.messages.locale!=='fr'||rawCookieReads!==0) throw Error('framework cookie reads must remain authoritative in the installed package');
console.log(JSON.stringify([web.localizeHref('/en/shop','fr'),typeof handle,typeof reroute,locale]));
`);
  pnpm(['exec','tsc','--project','tsconfig.json'],consumer);
  const result=spawnSync(process.execPath,[path.join(consumer,'output/consumer.js')],{cwd:consumer,encoding:'utf8'});
  assert.equal(result.status,0,result.stderr);
  assert.deepEqual(JSON.parse(result.stdout),['/fr/shop','function','function',null]);
  for(const name of ['web','sveltekit']) {
    const installed=path.join(consumer,'node_modules/@antepodeum/linguini-'+name);
    const map=JSON.parse(readFileSync(path.join(installed,'dist/index.d.ts.map'),'utf8'));
    for(const source of map.sources) readFileSync(path.resolve(installed,'dist',source),'utf8');
  }
});
