import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import test, {before} from 'node:test';
import {build} from 'vite';
import {createWebLocaleI18n} from '@antepodeum/linguini-web';

let module, clientSource;
async function buildKitClient(source, minify = false) {
  const entry = '\0kit-provider-test';
  const result = await build({
    configFile:false,logLevel:'silent',ssr:{noExternal:true,resolve:{conditions:['browser']}},
    plugins:[{
      name:'kit-provider-host',enforce:'pre',
      resolveId(id) {if (id === entry || id.startsWith('$app/')) return id;},
      load(id) {
        if (id === entry) return source;
        if (id === '$app/state') return 'export const page = {data:{linguini:{locale:"en"}}};';
        if (id === '$app/environment') return 'export const browser = true;';
        if (id === '$app/navigation') return `
          let go;
          export function setGoto(navigate) {go = navigate;}
          export function goto(href,options) {return go(href,options);}`;
      },
    }],
    build:{ssr:true,write:false,minify,target:'es2022',rollupOptions:{input:entry,preserveEntrySignatures:'strict'}},
  });
  const chunks = result.output.filter(item => item.type === 'chunk');
  assert.equal(chunks.length,1);
  assert.deepEqual(chunks[0].imports,[]);
  return chunks[0].code;
}

const client = fileURLToPath(new URL('../dist/client.js',import.meta.url));
before(async () => {
  clientSource = await buildKitClient(`
    export {createControls,createLinguiniRune,createLocaleSetter,navigate,getRequestLocale} from ${JSON.stringify(client)};
    export {page} from '$app/state';
    export {setGoto} from '$app/navigation';`);
  module = await import('data:text/javascript;base64,' + Buffer.from(clientSource).toString('base64'));
});

test('the Kit message provider automatically scopes direct locale changes to its incoming request', async context => {
  const previous = Object.getOwnPropertyDescriptor(globalThis,'window');
  Object.defineProperty(globalThis,'window',{configurable:true,value:{}});
  context.after(() => {if (previous) Object.defineProperty(globalThis,'window',previous); else delete globalThis.window;});
  let release;
  const published = [];
  const state = {
    getCurrentLocale:()=>module.page.data.linguini.locale,
    prepareLocale:locale=>new Promise(resolve=>{release=()=>resolve(locale);}),
    setCurrentLocale(locale) {published.push(locale);return locale;},
  };
  const runtime = {createLinguiniProvider:()=>({}),getTextDirection:()=> 'ltr'};
  const provider = module.createLinguiniRune(runtime,state);
  const change = provider.setLocale('fr');
  module.page.data.linguini = {locale:'en'};
  release();
  assert.equal(await change,'en');
  assert.deepEqual(published,[],'even a same-locale request replacement must invalidate older preparation');
  const setter = module.createLocaleSetter(state);
  const bound = module.createLinguiniRune(runtime,state,{setLocale:setter});
  assert.equal(bound.setLocale,setter);
  const sharedChange = setter('fr');
  module.page.data.linguini = {locale:'en'};
  release();
  assert.equal(await sharedChange,'en');
  assert.deepEqual(published,[]);
});

test('Kit reads the live page locale and returns the framework navigation promise', async context => {
  const calls = [];
  const previous = Object.getOwnPropertyDescriptor(globalThis,'document');
  let release, reject, pending, documentReads = 0;
  Object.defineProperty(globalThis,'document',{configurable:true,get() {
    documentReads++;
    return {documentElement:{lang:'ru'}};
  }});
  context.after(() => {
    if (previous) Object.defineProperty(globalThis,'document',previous);
    else delete globalThis.document;
  });
  module.setGoto((href, options) => {
    calls.push([href, options]);
    pending = new Promise((resolve, fail) => {release=resolve;reject=fail;});
    return pending;
  });
  assert.equal(module.getRequestLocale(),'en');
  const options = {replaceState:true,invalidateAll:false,keepFocus:true,noScroll:false,state:{tab:'account'}};
  const result = module.navigate('/fr/account',options);
  assert.equal(result,pending);
  assert.deepEqual(calls,[['/fr/account',options]]);
  module.page.data = {linguini:{locale:'fr'}};
  release();
  await result;
  assert.equal(module.getRequestLocale(),'fr');
  const failed = module.navigate('/en/account',{});
  const error = new Error('navigation failed');
  reject(error);
  await assert.rejects(failed,reason=>reason===error);
  assert.equal(documentReads,0);
  module.page.data = {};
  assert.equal(module.getRequestLocale(),'ru');
  assert.equal(documentReads,1);
});

test('Kit controls use only framework navigation and retain publication order', async context => {
  assert.equal(/window\.location\.(assign|replace)\(/.test(clientSource),false,'framework controls omit native browser navigation');
  const previous = Object.getOwnPropertyDescriptor(globalThis,'window');
  Object.defineProperty(globalThis,'window',{configurable:true,value:{location:{
    href:'https://example.test/en/page?tab=account',
    assign() {assert.fail('native location assignment');},
    replace() {assert.fail('native location replacement');},
  }}});
  context.after(() => {if (previous) Object.defineProperty(globalThis,'window',previous); else delete globalThis.window;});
  const web=createWebLocaleI18n({baseLocale:'en',locales:['en','fr']},
    {routing:{localePrefix:'always'},locale:{switch:{writesPath:true,writesCookie:false,writesLocalStorage:false}}},
    {origin:'https://example.test'});
  const events=[];
  let locale='en', release;
  module.setGoto((href, options) => {
    events.push(['navigate',href,options]);
    return new Promise(resolve => {release=resolve;});
  });
  const controls=module.createControls(web,{
    getCurrentLocale:()=>locale,
    async prepareLocale(value) {events.push(['prepare',value]);return value;},
    setCurrentLocale(value) {events.push(['publish',value]);locale=value;return value;},
    clearCurrentLocaleOverride() {events.push(['clear']);},
  },{refresh:()=>events.push(['refresh'])});
  const state={tab:'account'};
  const change=controls.setLocale('fr',{replaceState:true,keepFocus:false,state});
  await Promise.resolve();
  assert.deepEqual(events,[
    ['prepare','fr'],
    ['publish','fr'],
    ['navigate','https://example.test/fr/page?tab=account',{
      replaceState:true,invalidateAll:true,keepFocus:false,noScroll:true,state,
    }],
  ]);
  release();
  assert.equal(await change,'fr');
  assert.deepEqual(events.slice(-2),[['clear'],['refresh']]);
});

test('explicit Kit controls include only the selected browser persistence', async context => {
  const previous = ['window','document'].map(key=>[key,Object.getOwnPropertyDescriptor(globalThis,key)]);
  context.after(() => {
    for (const [key,descriptor] of previous) {
      if (descriptor) Object.defineProperty(globalThis,key,descriptor); else delete globalThis[key];
    }
  });
  const events=[];
  Object.defineProperty(globalThis,'window',{configurable:true,value:{localStorage:{
    setItem(key,value){events.push(['storage',key,value]);},
  }}});
  Object.defineProperty(globalThis,'document',{configurable:true,value:{
    set cookie(value){events.push(['cookie',value]);},
  }});
  for (const [factory,effect,selected,unselected] of [
    ['browserCookiePersistence','cookie',/Max-Age=/,/localStorage\.setItem/],
    ['browserStoragePersistence','storage',/localStorage\.setItem/,/document\.cookie|Max-Age=/],
    [undefined,undefined,undefined,/document\.cookie|Max-Age=|localStorage\.setItem/],
  ]) {
    const source=await buildKitClient(`
import {createControlsWithPersistence} from ${JSON.stringify(client)};
${factory ? `import {${factory}} from '@antepodeum/linguini-web/client';` : ''}
import {createWebLocaleI18n} from '@antepodeum/linguini-web';
const web=createWebLocaleI18n({baseLocale:'en',locales:['en','fr']},
  {locale:{switch:{writesPath:false,writesCookie:${effect==='cookie'},writesLocalStorage:${effect==='storage'}}},cookie:{secure:true}},
  {origin:'https://example.test'});
export function controls(state){return createControlsWithPersistence(web,state${factory ? `,${factory}(web)` : ''});}
`,true);
    if (selected) assert.equal(selected.test(source),true,factory);
    assert.equal(unselected.test(source),false,factory);
    assert.equal(/window\.location\.(assign|replace)\(/.test(source),false,factory);
    const {controls}=await import('data:text/javascript;base64,'+Buffer.from(source).toString('base64'));
    let locale='en';
    events.length=0;
    const settings=controls({
      getCurrentLocale:()=>locale,
      async prepareLocale(value){events.push(['prepare',value]);return value;},
      setCurrentLocale(value){events.push(['publish',value]);locale=value;return value;},
    });
    assert.equal(await settings.setLocale('fr'),'fr');
    assert.deepEqual(events.map(event=>event[0]),['prepare','publish',...(effect ? [effect] : [])]);
    if (effect==='cookie') assert.match(events[2][1],/^LINGUINI_LOCALE=fr;.*; Secure$/);
    if (effect==='storage') assert.deepEqual(events[2],['storage','LINGUINI_LOCALE','fr']);
  }
});
