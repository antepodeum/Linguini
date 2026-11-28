import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import test from 'node:test';
import {build,parseAst,version} from 'vite';
import linguini from '../dist/vite.js';
import {pageManifestSource} from '../dist/build/page-manifest.js';

async function serverLookup(source,paths) {
  const entry='\0page-manifest-test';
  const server=fileURLToPath(new URL('../dist/server.js',import.meta.url));
  const result=await build({configFile:false,logLevel:'silent',ssr:{noExternal:true},
    plugins:[{
      name:'page-manifest-host',
      enforce:'pre',
      resolveId(id){if(id===entry||id==='virtual:linguini/page-manifest'||id==='$app/paths'||id==='@sveltejs/kit')return id;},
      load(id){
        if(id===entry)return `export {getPagePayload} from ${JSON.stringify(server)};`;
        if(id==='virtual:linguini/page-manifest')return source;
        if(id==='$app/paths')return `export const base=${JSON.stringify(paths.base)},assets=${JSON.stringify(paths.assets)};`;
        if(id==='@sveltejs/kit')return 'export function redirect(){throw Error("unexpected redirect");}';
      },
    }],
    build:{ssr:true,write:false,minify:true,rollupOptions:{input:entry,preserveEntrySignatures:'strict',
      output:Number(version.split('.')[0])>=8?{codeSplitting:false}:{inlineDynamicImports:true}}},
  });
  const chunks=result.output.filter(item=>item.type==='chunk');
  assert.equal(chunks.length,1);
  // Rolldown metadata can retain removed dependencies; inspect the emitted program.
  assert.deepEqual(parseAst(chunks[0].code).body.filter(node=>node.type==='ImportDeclaration'||node.source),[]);
  return import('data:text/javascript;base64,'+Buffer.from(chunks[0].code).toString('base64'));
}

test('development page manifests omit inherited routes and locale entries',async()=>{
  const plugin=linguini().find(plugin=>plugin.name==='linguini-sveltekit-pages');
  plugin.configResolved({command:'serve'});
  const source=plugin.load('\0virtual:linguini/page-manifest');
  const {getPagePayload}=await serverLookup(source,{base:'/app',assets:''});
  const key='zz-linguini',failure=new Error('inherited manifest getter');
  Object.defineProperty(Object.prototype,key,{configurable:true,get(){throw failure;}});
  try {
    for(const routeId of ['/missing','constructor','__proto__',key]) {
      for(const locale of ['en','constructor','prototype','__proto__',key]) {
        assert.equal(await getPagePayload({routeId,locale}),undefined,`${routeId}/${locale}`);
      }
    }
  } finally {delete Object.prototype[key];}
});

test('production page manifests preserve own keys and reject inherited lookups through built server code',async()=>{
  const manifest=Object.fromEntries([
    ['/normal',Object.fromEntries([['en','assets/en.js'],['fr','assets/fr.js']])],
    ['__proto__',Object.fromEntries([['constructor','assets/constructor.js'],['__proto__','assets/proto.js']])],
    ['/quotes"\n[slug]',Object.fromEntries([['fr','assets/quoted"\n\\.js']])],
  ]);
  const source=pageManifestSource(manifest);
  const {payloads}=await import('data:text/javascript;base64,'+Buffer.from(source).toString('base64'));
  assert.equal(Object.getPrototypeOf(payloads),null);
  assert.deepEqual(Object.keys(payloads),Object.keys(manifest));
  for(const [routeId,locales] of Object.entries(manifest)) {
    assert.equal(Object.getPrototypeOf(payloads[routeId]),null);
    assert.deepEqual(Object.entries(payloads[routeId]),Object.entries(locales));
  }
  for(const paths of [{base:'/app',assets:''},{base:'/app',assets:'https://cdn.example/app'}]) {
    const {getPagePayload}=await serverLookup(source,paths);
    for(const [routeId,locales] of Object.entries(manifest)) {
      for(const [locale,file] of Object.entries(locales)) {
        assert.deepEqual(await getPagePayload({routeId,locale}),{url:(paths.assets||paths.base)+'/'+file});
      }
    }
    const key='zz-linguini',failure=new Error('inherited production manifest getter');
    Object.defineProperty(Object.prototype,key,{configurable:true,get(){throw failure;}});
    try {
      for(const routeId of ['/missing','constructor',key]) {
        assert.equal(await getPagePayload({routeId,locale:'en'}),undefined);
      }
      for(const locale of ['constructor','prototype','__proto__',key]) {
        assert.equal(await getPagePayload({routeId:'/normal',locale}),undefined);
      }
    } finally {delete Object.prototype[key];}
  }
});
