import assert from 'node:assert/strict';
import test from 'node:test';
import {execFile} from 'node:child_process';
import {cp,mkdir,mkdtemp,rm,symlink} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {promisify} from 'node:util';
import {createSsrServer} from './browser-host.mjs';

const run=promisify(execFile);
const repository=fileURLToPath(new URL('../../',import.meta.url));

test('Kit cookie state, persistence, redirects, and data requests share the real request lifecycle',{timeout:60_000},async context=>{
  await mkdir(join(repository,'target'),{recursive:true});
  const root=await mkdtemp(join(repository,'target','kit-cookies-'));
  context.after(()=>rm(root,{recursive:true,force:true}));
  await cp(join(repository,'tests/fixtures/sveltekit-cookies'),root,{recursive:true});
  await symlink(join(repository,'site/node_modules'),join(root,'node_modules'),process.platform==='win32'?'junction':'dir');
  const compiler=join(repository,'target/debug',process.platform==='win32'?'linguini.exe':'linguini');
  await run(process.execPath,[join(repository,'site/node_modules/vite/bin/vite.js'),'build'],{
    cwd:root,env:{...process.env,LINGUINI_COMMAND:compiler},maxBuffer:4*1024*1024,
  });
  const server=await createSsrServer(root);
  const respond=(path,headers={},protocol='http:')=>server.respond(new Request(`${protocol}//example.test${path}`,{headers}),{getClientAddress:()=> '127.0.0.1'});
  function localeCookie(response,locale,secure){
    const cookies=response.headers.getSetCookie().filter(value=>value.startsWith('LANG='));
    assert.equal(cookies.length,1,'the locale cookie must not be duplicated');
    assert.match(cookies[0],new RegExp(`^LANG=${locale};`));
    for(const attribute of ['Path=/','Max-Age=123','HttpOnly','SameSite=Strict']) assert.ok(cookies[0].includes(attribute),attribute);
    assert.equal(cookies[0].includes('; Secure'),secure);
  }
  for(const protocol of ['http:','https:']){
    const response=await respond('/fr/check',{},protocol);
    assert.equal(response.status,200);
    assert.ok((await response.text()).includes('FR_COOKIE_PAGE'));
    assert.equal(response.headers.get('x-cookie-during-render'),'fr');
    localeCookie(response,'fr',protocol==='https:');
  }
  const overridden=await respond('/fr/check',{cookie:'LANG=en','x-cookie-locale':'fr','x-session-cookie':'1'});
  assert.equal(overridden.status,200);
  assert.ok((await overridden.text()).includes('FR_COOKIE_PAGE'));
  assert.equal(overridden.headers.get('x-cookie-during-render'),'fr');
  localeCookie(overridden,'fr',false);
  assert.equal(overridden.headers.getSetCookie().filter(value=>value.startsWith('session=retained;')).length,1);
  const deleted=await respond('/en/check',{cookie:'LANG=fr','x-cookie-locale':'delete'});
  assert.equal(deleted.status,200);
  assert.ok((await deleted.text()).includes('EN_COOKIE_PAGE'));
  localeCookie(deleted,'en',false);
  const redirect=await respond('/en/check',{cookie:'LANG=fr'});
  assert.equal(redirect.status,307);assert.equal(redirect.headers.get('location'),'/fr/check');
  localeCookie(redirect,'fr',false);
  const data=await respond('/en/check/__data.json',{cookie:'LANG=fr'});
  assert.equal(data.status,200);
  assert.deepEqual(await data.json(),{type:'redirect',location:'/fr/check'});
  localeCookie(data,'fr',false);
  const switched=await respond('/locale/fr?return=/en/check?q=1');
  assert.equal(switched.status,303);assert.equal(switched.headers.get('location'),'/fr/check?q=1');
  localeCookie(switched,'fr',false);
  const blocked=await respond('/locale/fr?return=https%3A%2F%2Fevil.test%2F');
  assert.equal(blocked.status,303);assert.equal(new URL(blocked.headers.get('location'),'http://example.test').origin,'http://example.test');
  const readOnly=await respond('/fr/check',{cookie:'LANG=fr','x-cookie-read-only':'1'});
  assert.equal(readOnly.status,200);assert.deepEqual(readOnly.headers.getSetCookie(),[]);
  const excluded=await respond('/excluded');
  assert.equal(await excluded.text(),'excluded');assert.deepEqual(excluded.headers.getSetCookie(),[]);
  await Promise.all(['en','fr','en','fr'].map(async locale=>{
    const response=await respond(`/${locale}/check`);assert.equal(response.status,200);
    assert.ok((await response.text()).includes(locale.toUpperCase()+'_COOKIE_PAGE'));
    localeCookie(response,locale,false);
  }));
});
