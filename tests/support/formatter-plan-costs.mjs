// Compare actual native compiler output for equal and distinct numeric formatter plans.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {gzipSync,brotliCompressSync} from 'node:zlib';
import {build as vite7,version as version7} from '../../packages/vite/node_modules/vite/dist/node/index.js';
import {build as vite8,version as version8} from '../../site/node_modules/vite/dist/node/index.js';

const [before,after]=process.argv.slice(2);
if (!before||!after) throw Error('Usage: node tests/support/formatter-plan-costs.mjs BEFORE_BINARY AFTER_BINARY');
const repository=resolve(dirname(fileURLToPath(import.meta.url)),'../..');
const root=resolve(repository,'target/formatter-plan-costs');
rmSync(root,{recursive:true,force:true});
for (const [revision,compiler] of [['before',before],['after',after]]) {
  const directory=resolve(root,revision);
  mkdirSync(resolve(directory,'schema'),{recursive:true});
  mkdirSync(resolve(directory,'locales/lab'),{recursive:true});
  writeFileSync(resolve(directory,'package.json'),'{"type":"module"}');
  writeFileSync(resolve(directory,'linguini.toml'),'[project]\nname="formatter-plans"\ndefault_locale="en"\nlocales=["en","fr"]\n[paths]\nschema="schema"\nlocale="locales"\n[targets.ts]\nout="generated"\n');
  writeFileSync(resolve(directory,'schema/lab.lgs'),'root(value: Decimal)\n');
  const source='root = {value @currency(code = "USD")}|{value @currency(code = "CAD", display = "narrowSymbol")}|{value @currency(code = "CAD", display = "narrowSymbol", usage = "cash")}\n';
  for (const locale of ['en','fr']) writeFileSync(resolve(directory,`locales/lab/${locale}.lgl`),source);
  execFileSync(resolve(compiler),['build'],{cwd:directory,stdio:'pipe'});
  for (const locale of ['en','fr']) {
    const code=readFileSync(resolve(directory,`generated/locales/${locale}/_runtime.js`),'utf8');
    assert.equal((code.match(/function formatCurrency/g)??[]).length,locale==='en'&&revision==='after'?2:3);
    writeFileSync(resolve(directory,`${locale}.js`),`import {lab} from './generated/locales/${locale}/lab.js';export const message=lab.root;`);
  }
}
for (const [version,build] of [[version7,vite7],[version8,vite8]]) for (const locale of ['en','fr']) {
  let reference;
  for (const revision of ['before','after']) {
    const directory=resolve(root,revision);
    const result=await build({configFile:false,root:directory,logLevel:'silent',
      build:{write:false,minify:true,modulePreload:false,rollupOptions:{input:resolve(directory,`${locale}.js`),preserveEntrySignatures:'strict',output:{format:'es'}}},
    });
    const chunks=result.output.filter(item=>item.type==='chunk');
    assert.equal(chunks.length,1);assert.deepEqual(chunks[0].imports,[]);assert.deepEqual(chunks[0].dynamicImports,[]);
    const code=chunks[0].code,file=resolve(root,`${version}-${locale}-${revision}.mjs`);
    writeFileSync(file,code);
    const {message}=await import(pathToFileURL(file).href);
    const expected=locale==='en'?'$1.03|$1.03|$1.05':'1,03\u00a0$US|1,03\u00a0$|1,05\u00a0$';
    assert.equal(message('1.03'),expected);assert.equal(message({value:'1.03'}),expected);
    let reads=0,getters=0;
    const value={[Symbol.toPrimitive](hint){assert.equal(hint,'string');reads++;return '1.03';}};
    assert.equal(message(value),expected);
    assert.equal(message({get value(){getters++;return value;}}),expected);
    assert.equal(reads,6);assert.equal(getters,1);
    const error=new Error('coercion');
    assert.throws(()=>message({toString(){throw error;}}),failure=>failure===error);
    assert.throws(()=>message('invalid'),RangeError);
    const outputs=[-0,NaN,Infinity,-Infinity,123456789012345678901n,'9'.repeat(8192)].map(value=>message(value));
    if (revision==='before') reference={code,outputs};
    else {assert.deepEqual(outputs,reference.outputs);if(locale==='fr') assert.equal(code,reference.code,'distinct-plan control stays byte-identical');}
    console.log(JSON.stringify({version,locale,revision,raw:Buffer.byteLength(code),gzip:gzipSync(code).length,brotli:brotliCompressSync(code).length,coercions:reads,namedGetterReads:getters}));
  }
}
