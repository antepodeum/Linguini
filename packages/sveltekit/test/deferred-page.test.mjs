import assert from 'node:assert/strict';
import {mkdtemp,mkdir,writeFile,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import path from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import test from 'node:test';
import {build} from 'vite';

test('deferred records deduplicate preparation, follow locale changes, and stay scoped to their request', async context => {
  const root = await mkdtemp(path.join(tmpdir(),'linguini-deferred-records-'));
  context.after(() => rm(root,{recursive:true,force:true}));
  context.after(() => {delete globalThis.__linguiniPayloadTest;});
  await writeFile(path.join(root,'package.json'),'{"type":"module"}');
  const source = fileURLToPath(new URL('../dist/deferred-page.svelte.js',import.meta.url));
  const loaderSource = fileURLToPath(new URL('../dist/deferred-load.js',import.meta.url));
  const entry = '\0deferred-page-test';
  const result = await build({
    configFile:false,logLevel:'silent',ssr:{noExternal:true},
    plugins:[{
      name:'deferred-page-host',enforce:'pre',
      resolveId(id) {if (id === entry || id.startsWith('$app/')) return id;},
      load(id) {
        if (id === entry) return `export * from ${JSON.stringify(source)}; export {createClientLoad,registerPagePreparation} from ${JSON.stringify(loaderSource)}; export {page} from '$app/state';`;
        if (id === '$app/state') return 'export const page = {data:{},route:{id:"/lab"}};';
        if (id === '$app/environment') return 'export const browser = true;';
      },
    }],
    build:{ssr:true,write:false,target:'es2022',rollupOptions:{input:entry,preserveEntrySignatures:'strict'}},
  });
  const chunks = result.output.filter(item => item.type === 'chunk');
  assert.equal(chunks.length,1);
  const module = await import('data:text/javascript;base64,' + Buffer.from(chunks[0].code).toString('base64'));
  const control = {events:[],reads:[],gates:new Map(),notify:undefined};
  globalThis.__linguiniPayloadTest = control;
  let locale = 'fr';
  const getLocale = () => locale;
  function newRequest(route = '/lab') {
    locale = 'fr';
    module.page.data = {linguini:{locale},linguiniMessages:{0:'INITIAL'}};
    module.page.route = {id:route};
  }
  async function payload(directory,language,text) {
    await mkdir(directory,{recursive:true});
    const tag = path.basename(directory) + ':' + language;
    await writeFile(path.join(directory,language + '.js'),
      `const control = globalThis.__linguiniPayloadTest; control.events.push(${JSON.stringify(tag)});
       control.notify?.(${JSON.stringify(tag)}); await control.gates.get(${JSON.stringify(tag)});
       export const messages = new Proxy({1:${JSON.stringify(text)},2:()=>${JSON.stringify(text)}},{
         ownKeys(values){control.reads.push(${JSON.stringify(tag)});return Reflect.ownKeys(values);}
       });`);
    return tag;
  }
  function started(tag) {
    return new Promise(resolve => {control.notify = value => {if (value === tag) resolve();};});
  }
  const routes = directory => ({'/lab':pathToFileURL(directory + path.sep).href});

  module.page.data={};
  assert.equal(module.hasPreparedDeferredPage({'/lab':false}),false,'missing request metadata is not an initial-payload guarantee');
  newRequest();
  assert.equal(module.hasPreparedDeferredPage({'/lab':false}),true);
  assert.equal(module.hasPreparedDeferredPage({'/other':false}),false);
  assert.equal(module.hasPreparedDeferredPage({'/lab':'file:///additional/'}),false);
  assert.equal(module.hasPreparedDeferredPage({}),false);
  const first = path.join(root,'first');
  const firstTag = await payload(first,'fr','FIRST_FR');
  await payload(first,'en','FIRST_EN');
  let release;
  control.gates.set(firstTag,new Promise(resolve => {release=resolve;}));
  const evaluating = started(firstTag);
  const one = module.prepareDeferredPageMessages(routes(first),getLocale);
  const two = module.prepareDeferredPageMessages(routes(first),getLocale);
  await evaluating;
  const firstDirectory=pathToFileURL(first+path.sep).href;
  assert.equal(module.hasDeferredPageCoverage({'/lab':[firstDirectory]},'fr'),false,'pending payloads cannot cover another action');
  assert.equal(module.hasDeferredPageRecords('/lab','fr',[1]),false);
  assert.throws(() => module.getDeferredPageMessage(1,'fr'),/not prepared/);
  release();
  await Promise.all([one,two]);
  assert.equal(module.hasDeferredPageCoverage({'/lab':[firstDirectory]},'fr'),true);
  assert.equal(module.hasDeferredPageRecords('/lab','fr',[1,2]),true);
  assert.equal(module.hasDeferredPageRecords('/lab','fr',[1,3]),false);
  assert.equal(module.hasDeferredPageRecords('/other','fr',[1]),false);
  assert.equal(module.hasDeferredPageRecords('/lab','en',[1]),false);
  assert.equal(module.hasDeferredPageCoverage({'/other':[firstDirectory]},'fr'),false);
  assert.equal(module.hasDeferredPageCoverage({'/lab':[]},'fr'),false);
  assert.equal(module.hasDeferredPageCoverage(Object.create({'/lab':[firstDirectory]}),'fr'),false);
  assert.equal(control.events.filter(tag => tag === firstTag).length,1);
  assert.equal(module.getDeferredPageMessage(0,'fr'),'INITIAL');
  assert.equal(module.getDeferredPageMessage(1,'fr'),'FIRST_FR');
  const captured = module.getDeferredPageMessage(2,'fr');
  await module.prepareDeferredPageMessages(routes(first),getLocale);
  await module.prepareDeferredCurrentPageMessages('fr');
  assert.equal(module.getDeferredPageMessage(2,'fr'),captured);
  assert.deepEqual(control.reads,['first:fr'],'a ready payload must not merge its messages again');
  await module.prepareDeferredCurrentPageMessages('en');
  locale = 'en';
  assert.equal(module.hasDeferredPageCoverage({'/lab':[firstDirectory]},'en'),true);
  assert.equal(module.hasDeferredPageCoverage({'/lab':[firstDirectory]},'fr'),false,'readiness is locale-specific');
  assert.equal(module.getDeferredPageMessage(1,'en'),'FIRST_EN');
  assert.deepEqual(control.events,['first:fr','first:en']);

  module.registerPagePreparation(module.prepareDeferredNavigation);
  const load = module.createClientLoad();
  const incoming = {linguini:{locale:'en'}};
  const prepared = await load({data:incoming,route:{id:'/lab'}});
  assert.notEqual(prepared.linguini,incoming.linguini,'every publication needs a fresh identity, even for cached input data');
  assert.equal(module.getDeferredPageMessage(1,'fr'),'FIRST_FR','preparation must leave the current page unchanged');
  module.page.data = prepared;
  assert.equal(module.hasDeferredPageRecords('/lab','fr',[1]),false,'a new request cannot reuse old readiness');
  assert.equal(module.getDeferredPageMessage(1,'en'),'FIRST_EN');
  await module.prepareDeferredCurrentPageMessages('fr');
  assert.equal(module.getDeferredPageMessage(2,'fr'),captured);
  assert.deepEqual(control.events,['first:fr','first:en']);

  const thirdTag = await payload(first,'de','FIRST_DE');
  control.gates.set(thirdTag,new Promise(resolve => {release=resolve;}));
  const thirdStarted = started(thirdTag);
  const slower = load({data:{linguini:{locale:'de'}},route:{id:'/lab'}});
  await thirdStarted;
  const faster = await load({data:incoming,route:{id:'/lab'}});
  module.page.data = faster;
  release();
  await slower;
  assert.equal(module.page.data,faster,'a late incoming preparation must not publish over another navigation');
  assert.equal(module.getDeferredPageMessage(1,'en'),'FIRST_EN');
  const other = await load({data:{linguini:{locale:'xx'}},route:{id:'/other'}});
  assert.deepEqual(control.events,['first:fr','first:en','first:de'],'another route must not inherit activated lazy payloads');
  module.page.data = other;
  module.page.route = {id:'/other'};
  assert.throws(() => module.getDeferredPageMessage(1,'xx'),/not prepared/);

  newRequest('/other');
  assert.throws(() => module.getDeferredPageMessage(1,'fr'),/not prepared/);
  await module.prepareDeferredCurrentPageMessages('en');
  await assert.rejects(module.prepareDeferredPageMessages(routes(first),getLocale),{name:'AbortError'});
  assert.deepEqual(control.events,['first:fr','first:en','first:de']);

  newRequest();
  assert.equal(module.hasDeferredPageCoverage({'/lab':[firstDirectory]},'fr'),false,'cached files from another request do not activate its messages');
  const old = path.join(root,'old');
  const oldTag = await payload(old,'fr','OLD_REQUEST');
  control.gates.set(oldTag,new Promise(resolve => {release=resolve;}));
  const oldStarted = started(oldTag);
  const outdated = module.prepareDeferredPageMessages(routes(old),getLocale);
  const rejected = assert.rejects(outdated,{name:'AbortError'});
  await oldStarted;
  newRequest();
  release();
  await rejected;
  assert.throws(() => module.getDeferredPageMessage(1,'fr'),/not prepared/);

  const retry = path.join(root,'retry');
  await assert.rejects(module.prepareDeferredPageMessages(routes(retry),getLocale),/Cannot find module/);
  assert.equal(module.hasDeferredPageCoverage({'/lab':[pathToFileURL(retry+path.sep).href]},'fr'),false,'failed loads cannot cover an action');
  await module.prepareDeferredCurrentPageMessages('en');
  await payload(retry,'fr','RETRIED');
  await module.prepareDeferredPageMessages(routes(retry),getLocale);
  assert.equal(module.getDeferredPageMessage(1,'fr'),'RETRIED');

  // A subset must wait for an in-flight covering action without activating its own asset.
  newRequest();
  const wide = path.join(root,'wide'), subset = path.join(root,'subset');
  const wideTag = await payload(wide,'fr','WIDE_FR');
  await payload(wide,'en','WIDE_EN');
  const wideDirectory = pathToFileURL(wide+path.sep).href;
  control.gates.set(wideTag,new Promise(resolve => {release=resolve;}));
  const wideStarted = started(wideTag);
  const wideLoad = module.prepareDeferredPageMessages(routes(wide),getLocale);
  await wideStarted;
  const subsetLoad = module.prepareDeferredPageMessages(routes(subset),getLocale,{'/lab':[wideDirectory],'/other':[]});
  let subsetReady = false;
  subsetLoad.then(() => {subsetReady=true;});
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(subsetReady,false,'a pending payload is not ready for module evaluation');
  release();
  await Promise.all([wideLoad,subsetLoad]);
  assert.equal(module.getDeferredPageMessage(1,'fr'),'WIDE_FR');
  assert.equal(control.events.includes('subset:fr'),false);
  await module.prepareDeferredCurrentPageMessages('en');
  assert.equal(control.events.includes('subset:en'),false,'a covered subset must not become an active directory for later locale changes');
  assert.equal(module.getDeferredPageMessage(1,'en'),'WIDE_EN');

  newRequest();
  await payload(subset,'fr','SUBSET_FR');
  await module.prepareDeferredPageMessages(routes(subset),getLocale);
  const pendingWide = path.join(root,'pending-wide');
  const pendingTag = await payload(pendingWide,'fr','PENDING_WIDE');
  control.gates.set(pendingTag,new Promise(resolve => {release=resolve;}));
  const pendingStarted = started(pendingTag);
  const pendingLoad = module.prepareDeferredPageMessages(routes(pendingWide),getLocale);
  await pendingStarted;
  const readySubset = module.prepareDeferredPageMessages(routes(subset),getLocale,{'/lab':[routes(pendingWide)['/lab']]});
  let reused = false;
  readySubset.then(() => {reused=true;});
  await new Promise(resolve => setImmediate(resolve));
  const reusedWhilePending = reused;
  release();
  await Promise.all([pendingLoad,readySubset]);
  assert(reusedWhilePending,'a prepared subset must proceed while a covering payload is still pending');

  for (const change of ['request','route']) {
    newRequest();
    const interrupted = path.join(root,'interrupted-'+change), unused = path.join(root,'unused-'+change);
    const interruptedTag = await payload(interrupted,'fr','MUST_NOT_PUBLISH');
    control.gates.set(interruptedTag,new Promise(resolve => {release=resolve;}));
    const interruptedStarted = started(interruptedTag);
    const interruptedLoad = module.prepareDeferredPageMessages(routes(interrupted),getLocale);
    const wideAborted = assert.rejects(interruptedLoad,{name:'AbortError'});
    await interruptedStarted;
    const waiting = module.prepareDeferredPageMessages(routes(unused),getLocale,{'/lab':[pathToFileURL(interrupted+path.sep).href]});
    const subsetAborted = assert.rejects(waiting,{name:'AbortError'});
    if(change==='request') newRequest(); else module.page.route={id:'/other'};
    release();
    await Promise.all([wideAborted,subsetAborted]);
    assert.equal(control.events.includes('unused-'+change+':fr'),false);
    if(change==='request') assert.throws(() => module.getDeferredPageMessage(1,'fr'),/not prepared/);
  }

  newRequest();
  const frenchWide = path.join(root,'locale-wide'), englishSubset = path.join(root,'english-subset');
  const frenchTag = await payload(frenchWide,'fr','FRENCH_WIDE');
  await payload(frenchWide,'en','ENGLISH_WIDE');
  await payload(englishSubset,'en','ENGLISH_SUBSET');
  control.gates.set(frenchTag,new Promise(resolve => {release=resolve;}));
  const frenchStarted = started(frenchTag);
  const frenchLoading = module.prepareDeferredPageMessages(routes(frenchWide),getLocale);
  await frenchStarted;
  locale='en';
  await module.prepareDeferredPageMessages(routes(englishSubset),getLocale,{'/lab':[pathToFileURL(frenchWide+path.sep).href]});
  assert.equal(module.getDeferredPageMessage(1,'en'),'ENGLISH_SUBSET','a different locale cannot cover the required payload');
  release();
  await frenchLoading;

  // Loading the small action first must not force two requests on later locale changes.
  newRequest();
  const early = path.join(root,'early'), later = path.join(root,'later');
  const covering = {'/lab':[routes(later)['/lab']]};
  await payload(early,'fr','EARLY_FR');
  await payload(later,'fr','LATER_FR');
  await payload(later,'de','LATER_DE');
  await payload(later,'en','LATER_EN');
  await Promise.all([
    module.prepareDeferredPageMessages(routes(early),getLocale,covering),
    module.prepareDeferredPageMessages(routes(early),getLocale,covering),
  ]);
  assert.equal(control.reads.filter(tag=>tag==='early:fr').length,1,'concurrent calls must merge the subset only once');
  const earlyBinding = module.getDeferredPageMessage(2,'fr');
  await module.prepareDeferredPageMessages(routes(later),getLocale);
  assert.equal(module.getDeferredPageMessage(2,'fr'),earlyBinding);
  const beforeSwitch = control.events.length;
  await module.prepareDeferredCurrentPageMessages('de');
  assert.equal(module.getDeferredPageMessage(1,'de'),'LATER_DE');
  module.page.data = await load({data:incoming,route:{id:'/lab'}});
  assert.equal(module.getDeferredPageMessage(1,'en'),'LATER_EN');
  assert.deepEqual(control.events.slice(beforeSwitch),['later:de','later:en']);

  // Failure of the superset must not reject a valid, smaller payload.
  newRequest();
  const failing = path.join(root,'failing-wide'), surviving = path.join(root,'surviving-subset');
  await mkdir(failing,{recursive:true});
  await writeFile(path.join(failing,'fr.js'),
    `const control=globalThis.__linguiniPayloadTest;control.notify?.('failing-wide:fr');await control.gates.get('failing-wide:fr');throw Error('unused wide message');`);
  await payload(surviving,'fr','SUBSET_SURVIVES');
  control.gates.set('failing-wide:fr',new Promise(resolve => {release=resolve;}));
  const failureStarted = started('failing-wide:fr');
  const failureLoad = module.prepareDeferredPageMessages(routes(failing),getLocale);
  const expectedFailure = assert.rejects(failureLoad,/unused wide message/);
  await failureStarted;
  const survivingLoad = module.prepareDeferredPageMessages(routes(surviving),getLocale,{'/lab':[pathToFileURL(failing+path.sep).href]});
  release();
  await Promise.all([expectedFailure,survivingLoad]);
  assert.equal(module.getDeferredPageMessage(1,'fr'),'SUBSET_SURVIVES');
  assert.equal(control.events.filter(tag => tag === 'surviving-subset:fr').length,1);

  newRequest();
  const changing = path.join(root,'changing');
  const changingTag = await payload(changing,'fr','CHANGING_FR');
  await payload(changing,'en','CHANGING_EN');
  control.gates.set(changingTag,new Promise(resolve => {release=resolve;}));
  const changingStarted = started(changingTag);
  const changed = module.prepareDeferredPageMessages(routes(changing),getLocale);
  await changingStarted;
  locale = 'en';
  release();
  await changed;
  assert.equal(module.getDeferredPageMessage(1,'en'),'CHANGING_EN');

  // A failed switch must not discard a cold action still loading in the current locale.
  newRequest();
  const interrupted = path.join(root,'interrupted');
  const interruptedTag = await payload(interrupted,'fr','INTERRUPTED_FR');
  await payload(interrupted,'de','INTERRUPTED_DE');
  control.gates.set(interruptedTag,new Promise(resolve => {release=resolve;}));
  const interruptedStarted = started(interruptedTag);
  const original = module.prepareDeferredPageMessages(routes(interrupted),getLocale);
  await interruptedStarted;
  await assert.rejects(module.prepareDeferredCurrentPageMessages('en'),{code:'ERR_MODULE_NOT_FOUND'});
  release();
  await original;
  assert.equal(module.getDeferredPageMessage(1,'fr'),'INTERRUPTED_FR');
  await module.prepareDeferredCurrentPageMessages('de');
  assert.equal(module.getDeferredPageMessage(1,'de'),'INTERRUPTED_DE');

  newRequest();
  const overlapping = path.join(root,'overlapping');
  const slowTag = await payload(overlapping,'fr','OVERLAPPING_FR');
  await payload(overlapping,'en','OVERLAPPING_EN');
  control.gates.set(slowTag,new Promise(resolve => {release=resolve;}));
  const slowStarted = started(slowTag);
  const slow = module.prepareDeferredPageMessages(routes(overlapping),getLocale);
  await slowStarted;
  await module.prepareDeferredCurrentPageMessages('en');
  const joined = module.prepareDeferredPageMessages(routes(overlapping),getLocale);
  release();
  await Promise.all([slow,joined]);
  assert.equal(control.reads.filter(tag=>tag===slowTag).length,1,'an intervening switch must not hide a pending action');
  assert.equal(module.getDeferredPageMessage(1,'en'),'OVERLAPPING_EN');
  assert.equal(module.getDeferredPageMessage(1,'fr'),'OVERLAPPING_FR');

  newRequest();
  const loader = path.join(root,'loader');
  await payload(loader,'fr','LOADER_FR');
  const loaderTag = await payload(loader,'en','LOADER_EN');
  await module.prepareDeferredPageMessages(routes(loader),getLocale);
  control.gates.set(loaderTag,new Promise(resolve => {release=resolve;}));
  const loaderStarted = started(loaderTag);
  const loading = module.prepareDeferredCurrentPageMessages('en');
  await loaderStarted;
  newRequest();
  release();
  await loading;
  assert.throws(() => module.getDeferredPageMessage(1,'en'),/not prepared/);
});
