import assert from 'node:assert/strict';
import test from 'node:test';
import {execFile} from 'node:child_process';
import {cp,mkdir,mkdtemp,readFile,readdir,rm,symlink,writeFile} from 'node:fs/promises';
import {join,resolve,relative} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {promisify} from 'node:util';
import {gzipSync,brotliCompressSync} from 'node:zlib';
import {chromium} from 'playwright';
import {parseAst} from 'vite';
import {expectedCopy,evaluateCopy} from './server-copy.mjs';
import {serve,createSsrServer} from './browser-host.mjs';

const run=promisify(execFile);
const repository=fileURLToPath(new URL('../../',import.meta.url));
async function assertFormattedPage(page,locale) {
  for (const [field,value] of Object.entries(expectedCopy(locale))) {
    const selector=field==='title'?'h1':`[data-${field}]`;
    assert.equal(await page.locator(selector).textContent(),value,selector);
  }
}

async function buildFixture(context,single=false) {
  await mkdir(join(repository,'target'),{recursive:true});
  const root=await mkdtemp(join(repository,'target','kit-server-only-'));
  context.after(()=>rm(root,{recursive:true,force:true}));
  await cp(join(repository,'tests/fixtures/sveltekit-csr'),root,{recursive:true});
  if(single) {
    await rm(join(root,'linguini/locale/main/fr.lgl'));
    const config=join(root,'linguini.toml');
    await writeFile(config,(await readFile(config,'utf8')).replace('["en", "fr"]','["en"]'));
  }
  await symlink(join(repository,'site/node_modules'),join(root,'node_modules'),process.platform==='win32'?'junction':'dir');
  const compiler=process.env.LINGUINI_TEST_COMPILER ? resolve(process.env.LINGUINI_TEST_COMPILER)
    : join(repository,'target/debug',process.platform==='win32'?'linguini.exe':'linguini');
  await run(process.execPath,[join(repository,'site/node_modules/vite/bin/vite.js'),'build'],{
    cwd:root,env:{...process.env,LINGUINI_COMMAND:compiler,LINGUINI_FIXTURE_SINGLE:single?'1':'0'},maxBuffer:4*1024*1024,
  });
  return {root,compiler};
}

test('one locale binds static messages directly and preserves exact deferred selections', {timeout:60_000}, async context => {
  const {root}=await buildFixture(context,true);
  const outputRoot=join(root,'build');
  const {payloads}=await import(pathToFileURL(join(root,'.svelte-kit/output/server/linguini-page-manifest.js')).href);
  assert.equal(payloads['/hydrated'],undefined);
  assert.equal(payloads['/variants'],undefined);
  const shared=payloads['/formatters'].en;
  assert.equal(payloads['/variants-prepared'].en,shared);
  const {messages}=await import(pathToFileURL(join(outputRoot,shared)).href);
  assert.deepEqual(Object.values(messages).sort(),['EN_NESTED','EN_SERVER_ONLY']);
  const browser=await chromium.launch();
  context.after(()=>browser.close());
  for(const live of [false,true]) {
    const origin=await serve(context,{outputRoot,ssr:live?await createSsrServer(root):undefined});
    const page=await browser.newPage();
    try {
      const errors=[],requests=[];
      page.on('pageerror',error=>errors.push(error.message));
      page.on('console',message=>{if(/hydration_/i.test(message.text())) errors.push(message.text());});
      page.on('request',request=>{if(request.url().includes('/assets/linguini/')) requests.push(request.url());});
      const response=await page.goto(origin+'/en/hydrated/');
      assert.doesNotMatch((response.headers().link??'')+await response.text(),/assets\/linguini\//);
      assert.equal(await page.locator('h1').textContent(),'EN_CLIENT_PAGE');
      await page.getByRole('button',{name:'Clicks 0'}).click();
      assert.equal(await page.getByRole('button').textContent(),'Clicks 1');
      assert.deepEqual(requests,[]);
      await page.goto(origin+'/en/variants/');
      for(const [name,value,count] of [
        ['One','EN_CLIENT_PAGE:1',0],
        ['Two','EN_SERVER_ONLY:2',1],
        ['Both','EN_SERVER_ONLY/EN_NESTED:3',2],
        ['Two','EN_SERVER_ONLY:4',2],
      ]) {
        await page.getByRole('button',{name,exact:true}).click();
        await page.locator('[data-variant]').filter({hasText:value}).waitFor();
        assert.equal(requests.length,count);
      }
      assert.equal(requests[1],origin+'/'+shared);
      requests.length=0;
      await page.goto(origin+'/en/formatters/');
      await page.getByRole('button',{name:'Clicks 0'}).click();
      await assertFormattedPage(page,'en');
      assert.deepEqual(requests,[origin+'/'+shared]);
      assert.deepEqual(errors,[]);
    } finally {await page.close();}
  }
});

test('CSR-disabled pages render localization without client payloads, and children can re-enable hydration', {timeout:60_000}, async context => {
  const {root,compiler}=await buildFixture(context);
  const generated=join(root,'src/lib/generated/linguini');
  const manifestPath=join(generated,'bundler/manifest.json');
  const initialManifest=await readFile(manifestPath,'utf8');
  const native=JSON.parse(initialManifest);
  const application=native.applications['src/routes/hydrated/+page.svelte'];
  assert.deepEqual(application.unresolved,[]);
  assert.equal(application.imports[0].transformable,true);
  assert.equal(application.references[0].kind,'value');
  assert.equal(application.references[0].message,'main.client_title');
  await run(compiler,['build','--svelte','--svelte-host-module','@antepodeum/linguini-sveltekit/client'],{cwd:root});
  assert.equal(await readFile(manifestPath,'utf8'),initialManifest,'warm native metadata must retain exact expression boundaries');
  const {payloads}=await import(pathToFileURL(join(root,'.svelte-kit/output/server/linguini-page-manifest.js')).href);
  assert.equal(Object.getPrototypeOf(payloads),null);
  for(const locales of Object.values(payloads)) assert.equal(Object.getPrototypeOf(locales),null);
  const outputRoot=join(root,'build');
  const initialFiles=new Set(Object.values(payloads).flatMap(locales=>Object.values(locales)));
  const additionalFiles=(await readdir(outputRoot,{recursive:true})).map(file=>file.replaceAll('\\','/'))
    .filter(file=>file.includes('/assets/linguini/')&&file.endsWith('.js')&&!initialFiles.has(file));
  const entries=Object.keys(native.messages).sort();
  const titleId=entries.indexOf('main.title');
  assert.notEqual(titleId,-1);
  const nestedId=entries.indexOf('main.nested.label');
  assert.notEqual(nestedId,-1);
  const variants={};
  const combined={};
  for(const locale of ['en','fr']) {
    const files=additionalFiles.filter(file=>file.endsWith('/'+locale+'.js'));
    assert.equal(files.length,2,'distinct nonempty selections emit one additional file each per locale');
    for(const file of files) {
      const {messages}=await import(pathToFileURL(join(outputRoot,file)).href);
      const count=Object.keys(messages).length;
      assert.ok(count===1||count===2);
      const selected=count===1?variants:combined;
      assert.equal(selected[locale],undefined,'each exact selection has one asset');
      selected[locale]=file;
      assert.deepEqual(Object.keys(messages),[titleId,...(count===2?[nestedId]:[])].sort((a,b)=>a-b).map(String));
      assert.equal(messages[titleId],locale.toUpperCase()+'_SERVER_ONLY');
      if(count===2) assert.equal(messages[nestedId],locale.toUpperCase()+'_NESTED');
      const code=await readFile(join(outputRoot,file));
      context.diagnostic(JSON.stringify({page:'variants',locale,raw:code.length,gzip:gzipSync(code).length,brotli:brotliCompressSync(code).length,messages:count}));
    }
    assert.ok(variants[locale]&&combined[locale]);
  }
  const clientManifest=JSON.parse(await readFile(join(root,'.svelte-kit/output/client/.vite/manifest.json'),'utf8'));
  const variantModule=clientManifest['src/lib/variant-copy.ts'].file;
  const preparedChunks=[];
  for(const file of new Set(Object.values(clientManifest).map(entry=>entry.file))) {
    if(file.endsWith('.js')&&(await readFile(join(outputRoot,file),'utf8')).includes('data-prepared-text')) preparedChunks.push(file);
  }
  assert.equal(preparedChunks.length,1,'the prepared page has one component owner');
  const pending=[...preparedChunks],visited=new Set();
  while(pending.length) {
    const file=pending.pop();
    if(visited.has(file)) continue;
    visited.add(file);
    const code=await readFile(join(outputRoot,file),'utf8');
    assert.doesNotMatch(code,/data-variant-ssr/,'a shared preparation helper must not import another page component');
    for(const statement of parseAst(code).body) {
      if(statement.type!=='ImportDeclaration') continue;
      const dependency=relative(outputRoot,fileURLToPath(new URL(statement.source.value,pathToFileURL(join(outputRoot,file))))).replaceAll('\\','/');
      assert.ok(!dependency.startsWith('../'),'browser dependencies stay inside the output tree');
      pending.push(dependency);
    }
  }
  const assertContent=(html,locale,route) => {
    assert.match(html,new RegExp(`<html lang="${locale}"`));
    const prefix=locale.toUpperCase();
    assert.ok(html.includes(prefix+'_LAYOUT'));
    assert.doesNotMatch(html,/DO_NOT_SHIP/);
    if(route==='hydrated') {
      assert.ok(html.includes(prefix+'_CLIENT_PAGE'));
      assert.doesNotMatch(html,/SERVER_ONLY|EN_NESTED|FR_NESTED/);
    } else {
      for (const [field,value] of Object.entries(expectedCopy(locale))) {
        const tag=field==='title'?'h1':`data-${field}`;
        const text=html.match(new RegExp(`<[^>]*\\b${tag}\\b[^>]*>([^<]*)<`))?.[1];
        assert.equal(text,value,`${route}/${locale} ${field}`);
      }
      if(route!=='formatters') assert.doesNotMatch(html,/<script\b|modulepreload|\/assets\/linguini\//);
    }
  };
  for(const locale of ['en','fr']) {
    for(const route of ['server-only','explicit-off','hydrated','formatters']) {
      const html=await readFile(join(outputRoot,locale,route,'index.html'),'utf8');
      assertContent(html,locale,route);
      if(route==='hydrated'||route==='formatters') assert.ok(html.includes('/'+payloads['/'+route][locale]));
    }
    const payloadFile=join(outputRoot,payloads['/hydrated'][locale]);
    const payload=await import(pathToFileURL(payloadFile).href);
    assert.deepEqual(Object.values(payload.messages).sort(),[locale.toUpperCase()+'_CLIENT_PAGE',locale.toUpperCase()+'_LAYOUT'].sort());
    const code=await readFile(payloadFile,'utf8');
    assert.doesNotMatch(code,/SERVER_ONLY|parseGeneratedDecimal|coerceDate|DKK|Reiwa|Heisei|平成|令和|Chaitra|chaitra|Śaka|DO_NOT_SHIP/);
    const preparedPayload=await import(pathToFileURL(join(outputRoot,payloads['/variants-prepared'][locale])).href);
    assert.deepEqual(Object.values(preparedPayload.messages).sort(),['LAYOUT','CLIENT_PAGE','SERVER_ONLY','NESTED'].map(value=>locale.toUpperCase()+'_'+value).sort());
    const preparedCode=await readFile(join(outputRoot,payloads['/variants-prepared'][locale]));
    context.diagnostic(JSON.stringify({page:'variants-prepared',locale,raw:preparedCode.length,gzip:gzipSync(preparedCode).length,brotli:brotliCompressSync(preparedCode).length,messages:4}));
    const formatterFile=join(outputRoot,payloads['/formatters'][locale]);
    const formatterPayload=await import(pathToFileURL(formatterFile).href);
    assert.equal(Object.keys(formatterPayload.messages).length,29);
    assert.equal(Object.values(formatterPayload.messages).filter(value=>typeof value==='function').length,26);
    const {main}=await import(pathToFileURL(join(generated,'locales',locale,'main.js')).href);
    assert.deepEqual(evaluateCopy(main),expectedCopy(locale));
    const pageMain={nested:{}};
    for (const [id,message] of Object.entries(formatterPayload.messages)) {
      const [,name,child]=entries[id].split('.');
      if (child) pageMain[name][child]=message;
      else pageMain[name]=message;
    }
    assert.deepEqual(evaluateCopy(pageMain),expectedCopy(locale));
    const formatterCode=await readFile(formatterFile,'utf8');
    context.diagnostic(JSON.stringify({page:'formatters',locale,raw:Buffer.byteLength(formatterCode),gzip:gzipSync(formatterCode).length,brotli:brotliCompressSync(formatterCode).length}));
    assert.doesNotMatch(formatterCode,/CLIENT_PAGE|DO_NOT_SHIP|Intl\.|availableFormats|import\(/);
    const inactive=locale==='fr'?'EN':'FR';
    assert.doesNotMatch(formatterCode,new RegExp(inactive+'_(LAYOUT|SERVER_ONLY|NESTED)'));
    assert.match(formatterCode,/EN_FALLBACK/,'base-only formatter must be folded into the selected payload');
  }
  const ssr=await createSsrServer(root);
  await Promise.all(['en','fr'].flatMap(locale=>['server-only','explicit-off','hydrated','formatters'].map(async route=>{
    const response=await ssr.respond(new Request(`http://localhost/${locale}/${route}/`),{getClientAddress:()=> '127.0.0.1'});
    assert.equal(response.status,200);
    assertContent(await response.text(),locale,route);
    const header=response.headers.get('link')??'';
    if(route==='hydrated'||route==='formatters') assert.ok(header.includes('/'+payloads['/'+route][locale]));
    else assert.doesNotMatch(header,/modulepreload|\/assets\/linguini\//);
  })));
  for(const locale of ['en','fr']) {
    const prerender=await readFile(join(outputRoot,locale,'variants/index.html'),'utf8');
    assert.match(prerender,new RegExp(`data-variant-ssr[^>]*>${locale.toUpperCase()}_SERVER_ONLY:`));
    const prepared=await readFile(join(outputRoot,locale,'variants-prepared/index.html'),'utf8');
    assert.ok(prepared.includes(locale.toUpperCase()+'_SERVER_ONLY'));
    assert.ok(prepared.includes(locale.toUpperCase()+'_CLIENT_PAGE/'+locale.toUpperCase()+'_NESTED'));
  }
  await Promise.all(['en','fr'].map(async locale=>{
    const response=await ssr.respond(new Request(`http://localhost/${locale}/variants/`),{getClientAddress:()=> '127.0.0.1'});
    assert.equal(response.status,200);
    assert.match(await response.text(),new RegExp(`data-variant-ssr[^>]*>${locale.toUpperCase()}_SERVER_ONLY:`));
    assert.ok(response.headers.get('link').includes('/'+payloads['/variants'][locale]));
    const prepared=await ssr.respond(new Request(`http://localhost/${locale}/variants-prepared/`),{getClientAddress:()=> '127.0.0.1'});
    assert.equal(prepared.status,200);
    const html=await prepared.text();
    assert.ok(html.includes(locale.toUpperCase()+'_SERVER_ONLY'));
    assert.ok(html.includes(locale.toUpperCase()+'_CLIENT_PAGE/'+locale.toUpperCase()+'_NESTED'));
    assert.ok(prepared.headers.get('link').includes('/'+payloads['/variants-prepared'][locale]));
  }));
  const browser=await chromium.launch();
  context.after(()=>browser.close());
  for(const live of [false,true]) {
    const origin=await serve(context,{outputRoot,ssr:live?ssr:undefined});
    for(const javaScriptEnabled of [true,false]) {
      const session=await browser.newContext({javaScriptEnabled});
      try {
        const page=await session.newPage();
        const errors=[];const scripts=[];
        page.on('pageerror',error=>errors.push(error.message));
        page.on('console',message=>{if (/hydration_/i.test(message.text())) errors.push(message.text());});
        page.on('request',request=>{if(request.resourceType()==='script'||request.url().includes('/assets/linguini/'))scripts.push(request.url());});
        for(const route of ['server-only','explicit-off']) {
          await page.goto(`${origin}/fr/${route}/`);
          assert.equal(await page.locator('h1').textContent(),'FR_SERVER_ONLY');
          assert.equal(await page.locator('[data-count]').textContent(),'plusieurs pommes');
          assert.deepEqual(scripts,[],'server-only rendering must request no JavaScript or locale payload');
        }
        assert.deepEqual(errors,[]);
        for(const locale of ['en','fr']) {
          scripts.length=0;
          await page.goto(`${origin}/${locale}/formatters/`);
          await assertFormattedPage(page,locale);
          if(javaScriptEnabled) {
            await page.getByRole('button',{name:'Clicks 0'}).click();
            assert.equal(await page.getByRole('button').textContent(),'Clicks 1');
            await assertFormattedPage(page,locale);
            assert.deepEqual(scripts.filter(url=>url.includes('/assets/linguini/')),[`${origin}/`+payloads['/formatters'][locale]]);
          } else assert.deepEqual(scripts.filter(url=>url.includes('/assets/linguini/')),[],'formatter SSR needs no locale request');
        }
        assert.deepEqual(errors,[]);
        if(javaScriptEnabled) {
          await page.goto(`${origin}/en/hydrated/`);
          await page.getByRole('button',{name:'Clicks 0'}).click();
          assert.equal(await page.getByRole('button').textContent(),'Clicks 1');
          assert.equal(scripts.filter(url=>url.endsWith('/'+payloads['/hydrated'].en)).length,1);
          assert.ok(!scripts.some(url=>url.endsWith('/'+payloads['/hydrated'].fr)));
          scripts.length=0;
          await page.getByRole('link',{name:'French server page'}).click();
          assert.equal(await page.locator('h1').textContent(),'FR_SERVER_ONLY');
          assert.deepEqual(scripts,[],'an explicit full-page transition needs no destination locale payload');
          assert.deepEqual(errors,[]);
        }
        scripts.length=0;
        await page.goto(`${origin}/en/variants/`);
        assert.equal(await page.locator('h1').textContent(),'EN_CLIENT_PAGE');
        assert.match(await page.locator('[data-variant-ssr]').textContent(),/^EN_SERVER_ONLY:/);
        const messageRequests=()=>scripts.filter(url=>url.includes('/assets/linguini/'));
        if(javaScriptEnabled) {
          await page.locator('button:not([disabled])').first().waitFor();
          const initial=origin+'/'+payloads['/variants'].en;
          const delivered=[...new Set(scripts.filter(url=>url.endsWith('.js')))];
          const costs=await Promise.all(delivered.map(async url=>{
            const code=await readFile(join(outputRoot,new URL(url).pathname));
            assert.doesNotMatch(code.toString(),/resolveLocaleSync|getCanonicalRedirect|Duplicate locale source:/,
              `${url}: locale resolution belongs to the request hook`);
            return {raw:code.length,gzip:gzipSync(code).length,brotli:brotliCompressSync(code).length};
          }));
          context.diagnostic(JSON.stringify({page:'variants-initial-client',live,files:delivered.length,
            ...Object.fromEntries(['raw','gzip','brotli'].map(key=>[key,costs.reduce((sum,cost)=>sum+cost[key],0)]))}));
          const first=scripts.length;
          await page.getByRole('button',{name:'One',exact:true}).click();
          await page.locator('[data-variant]').filter({hasText:'EN_CLIENT_PAGE:1'}).waitFor();
          assert.deepEqual(messageRequests(),[initial],'prepared variant must not request a locale asset');
          assert.equal(await page.evaluate(async url=>Object.keys(await import(url)).length,origin+'/'+variantModule),3,'only consumed action exports survive host optimization');
          assert.deepEqual(scripts.slice(first).filter(url=>url.endsWith('.js')),[origin+'/'+variantModule]);
          const second=scripts.length;
          let releaseCombined,combinedStarted;
          const heldCombined=new Promise(resolve=>{releaseCombined=resolve;});
          const requestedCombined=new Promise(resolve=>{combinedStarted=resolve;});
          const combinedUrl=origin+'/'+combined.en;
          await page.route(combinedUrl,async route=>{combinedStarted();await heldCombined;await route.continue();});
          await page.getByRole('button',{name:'Both',exact:true}).click();
          await requestedCombined;
          await page.getByRole('button',{name:'Two',exact:true}).click();
          releaseCombined();
          await page.locator('[data-variant]').filter({hasText:/^EN_SERVER_ONLY(?:\/EN_NESTED)?:3$/}).waitFor();
          await page.unroute(combinedUrl);
          assert.deepEqual(scripts.slice(second).filter(url=>url.endsWith('.js')),[combinedUrl],
            'a subset action must share its in-flight superset instead of fetching another locale asset');
          await page.getByRole('button',{name:'Two',exact:true}).click();
          await page.locator('[data-variant]').filter({hasText:'EN_SERVER_ONLY:4'}).waitFor();
          assert.deepEqual(messageRequests(),[initial,origin+'/'+combined.en],'an active completed superset covers its subset without another request');
          const switching=scripts.length;
          await page.getByRole('button',{name:'French',exact:true}).click();
          await page.locator('h1').filter({hasText:'FR_CLIENT_PAGE'}).waitFor();
          assert.deepEqual(scripts.slice(switching).filter(url=>url.endsWith('.js')).sort(),
            [origin+'/'+payloads['/variants'].fr,origin+'/'+combined.fr].sort());
          const prepared=scripts.length;
          await page.getByRole('button',{name:'Two',exact:true}).click();
          await page.locator('[data-variant]').filter({hasText:'FR_SERVER_ONLY:5'}).waitFor();
          assert.equal(scripts.length,prepared,'prepared locale changes retain the same cached module and payload');
          const navigating=scripts.length;
          await page.getByRole('link',{name:'Prepared page'}).click();
          await page.locator('h1').filter({hasText:'EN_SERVER_ONLY'}).waitFor();
          await page.locator('button:not([disabled])').first().waitFor();
          assert.deepEqual(scripts.slice(navigating).filter(url=>url.includes('/assets/linguini/')),[origin+'/'+payloads['/variants-prepared'].en]);
          const ready=scripts.length;
          await page.getByRole('button',{name:'Both',exact:true}).click();
          await page.locator('[data-variant]').filter({hasText:'EN_SERVER_ONLY/EN_NESTED:6'}).waitFor();
          assert.equal(scripts.length,ready,'a shared caller must use the prepared page payload and cached native module');
          await page.getByRole('button',{name:'French',exact:true}).click();
          await page.locator('h1').filter({hasText:'FR_SERVER_ONLY'}).waitFor();
          assert.deepEqual(scripts.slice(ready).filter(url=>url.endsWith('.js')),[origin+'/'+payloads['/variants-prepared'].fr],'a new route must not inherit activated additional payloads');
          const french=scripts.length;
          await page.getByRole('button',{name:'Both',exact:true}).click();
          await page.locator('[data-variant]').filter({hasText:'FR_SERVER_ONLY/FR_NESTED:7'}).waitFor();
          assert.equal(scripts.length,french);

          // Reverse the activation order in a fresh document. The next locale needs only Both.
          scripts.length=0;
          await page.goto(`${origin}/en/variants/`);
          await page.getByRole('button',{name:'Two',exact:true}).click();
          await page.locator('[data-variant]').filter({hasText:'EN_SERVER_ONLY:1'}).waitFor();
          await page.getByRole('button',{name:'Both',exact:true}).click();
          await page.locator('[data-variant]').filter({hasText:'EN_SERVER_ONLY/EN_NESTED:2'}).waitFor();
          assert.deepEqual(messageRequests(),[initial,origin+'/'+variants.en,combinedUrl]);
          scripts.length=0;
          await page.getByRole('button',{name:'French',exact:true}).click();
          await page.locator('h1').filter({hasText:'FR_CLIENT_PAGE'}).waitFor();
          await page.getByRole('button',{name:'Two',exact:true}).click();
          await page.locator('[data-variant]').filter({hasText:'FR_SERVER_ONLY:3'}).waitFor();
          assert.deepEqual(messageRequests().sort(),[origin+'/'+payloads['/variants'].fr,origin+'/'+combined.fr].sort());
        } else assert.deepEqual(messageRequests(),[],'SSR variant data requires no browser localization payload');
        if(!javaScriptEnabled) {
          scripts.length=0;
          await page.goto(`${origin}/fr/variants-prepared/`);
          assert.equal(await page.locator('h1').textContent(),'FR_SERVER_ONLY');
          assert.equal(await page.locator('[data-prepared-text]').textContent(),'FR_CLIENT_PAGE/FR_NESTED');
          assert.deepEqual(messageRequests(),[],'prepared-page SSR needs no browser locale payload');
        }
        assert.deepEqual(errors,[]);
      } finally {await session.close();}
    }
  }
});
