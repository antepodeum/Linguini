import assert from 'node:assert/strict';
import test from 'node:test';
import {execFile} from 'node:child_process';
import {cp,mkdir,mkdtemp,readFile,rm,symlink} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {promisify} from 'node:util';
import {chromium} from 'playwright';
import {serve,createSsrServer} from './browser-host.mjs';

const run=promisify(execFile);
const repository=fileURLToPath(new URL('../../',import.meta.url));

test('CSR-disabled pages render localization without client payloads, and children can re-enable hydration', {timeout:60_000}, async context => {
  await mkdir(join(repository,'target'),{recursive:true});
  const root=await mkdtemp(join(repository,'target','kit-server-only-'));
  context.after(()=>rm(root,{recursive:true,force:true}));
  await cp(join(repository,'tests/fixtures/sveltekit-csr'),root,{recursive:true});
  await symlink(join(repository,'site/node_modules'),join(root,'node_modules'),process.platform==='win32'?'junction':'dir');
  const compiler=join(repository,'target/debug',process.platform==='win32'?'linguini.exe':'linguini');
  await run(process.execPath,[join(repository,'site/node_modules/vite/bin/vite.js'),'build'],{
    cwd:root,env:{...process.env,LINGUINI_COMMAND:compiler},maxBuffer:4*1024*1024,
  });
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
  const outputRoot=join(root,'build');
  const assertContent=(html,locale,route) => {
    assert.match(html,new RegExp(`<html lang="${locale}"`));
    const prefix=locale.toUpperCase();
    assert.ok(html.includes(prefix+'_LAYOUT'));
    assert.doesNotMatch(html,/DO_NOT_SHIP/);
    if(route==='hydrated') {
      assert.ok(html.includes(prefix+'_CLIENT_PAGE'));
      assert.doesNotMatch(html,/SERVER_ONLY|EN_NESTED|FR_NESTED/);
    } else {
      for(const value of [prefix+'_SERVER_ONLY',prefix+'_NESTED',prefix+'_INLINE_MANY',locale==='fr'?'DIRECT_POMMES':'DIRECT_APPLES',locale==='fr'?'Bonjour Ada':'Hello Ada',locale==='fr'?'plusieurs pommes':'many apples',locale==='fr'?'02/01/2024':'01/02/2024']) assert.ok(html.includes(value),value);
      assert.doesNotMatch(html,/<script\b|modulepreload|\/assets\/linguini\//);
    }
  };
  for(const locale of ['en','fr']) {
    for(const route of ['server-only','explicit-off','hydrated']) {
      const html=await readFile(join(outputRoot,locale,route,'index.html'),'utf8');
      assertContent(html,locale,route);
      if(route==='hydrated') assert.ok(html.includes('/'+payloads['/hydrated'][locale]));
    }
    const payloadFile=join(outputRoot,payloads['/hydrated'][locale]);
    const payload=await import(pathToFileURL(payloadFile).href);
    assert.deepEqual(Object.values(payload.messages).sort(),[locale.toUpperCase()+'_CLIENT_PAGE',locale.toUpperCase()+'_LAYOUT'].sort());
    const code=await readFile(payloadFile,'utf8');
    assert.doesNotMatch(code,/SERVER_ONLY|parseGeneratedDecimal|coerceDate|DO_NOT_SHIP/);
  }
  const ssr=await createSsrServer(root);
  await Promise.all(['en','fr'].flatMap(locale=>['server-only','explicit-off','hydrated'].map(async route=>{
    const response=await ssr.respond(new Request(`http://localhost/${locale}/${route}/`),{getClientAddress:()=> '127.0.0.1'});
    assert.equal(response.status,200);
    assertContent(await response.text(),locale,route);
    const header=response.headers.get('link')??'';
    if(route==='hydrated') assert.ok(header.includes('/'+payloads['/hydrated'][locale]));
    else assert.doesNotMatch(header,/modulepreload|\/assets\/linguini\//);
  })));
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
        page.on('request',request=>{if(request.resourceType()==='script'||request.url().includes('/assets/linguini/'))scripts.push(request.url());});
        for(const route of ['server-only','explicit-off']) {
          await page.goto(`${origin}/fr/${route}/`);
          assert.equal(await page.locator('h1').textContent(),'FR_SERVER_ONLY');
          assert.equal(await page.locator('[data-count]').textContent(),'plusieurs pommes');
          assert.deepEqual(scripts,[],'server-only rendering must request no JavaScript or locale payload');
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
      } finally {await session.close();}
    }
  }
});
