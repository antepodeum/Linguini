// Maintainer audit: build identical source projects with preserved before/after compilers.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {gzipSync,brotliCompressSync} from 'node:zlib';
import {build as vite7,version as version7} from '../../packages/vite/node_modules/vite/dist/node/index.js';
import {build as vite8,version as version8} from '../../site/node_modules/vite/dist/node/index.js';

const [before,after,...requested]=process.argv.slice(2);
if (!before||!after) throw Error('Usage: node tests/support/plural-fraction-costs.mjs BEFORE_BINARY AFTER_BINARY [LOCALES...]');
const locales=requested.length?requested:['da','lt'];
assert.ok(locales.every(locale=>['da','lt','lv','mk','sr','is'].includes(locale)),'unknown audit locale');
const repository=resolve(dirname(fileURLToPath(import.meta.url)),'../..');
const root=resolve(repository,'target/plural-fraction-costs');
rmSync(root,{recursive:true,force:true});
const projects=[];
for (const [revision,compiler] of [['before',before],['after',after]]) {
  const directory=resolve(root,revision);
  mkdirSync(resolve(directory,'schema'),{recursive:true});
  mkdirSync(resolve(directory,'locales/lab'),{recursive:true});
  writeFileSync(resolve(directory,'package.json'),'{"type":"module"}');
  writeFileSync(resolve(directory,'linguini.toml'),`[project]\nname="plural-fractions"\ndefault_locale=${JSON.stringify(locales[0])}\nlocales=${JSON.stringify(locales)}\n[paths]\nschema="schema"\nlocale="locales"\n[targets.ts]\nout="generated"\n`);
  writeFileSync(resolve(directory,'schema/lab.lgs'),'root(value: Number)\n');
  for (const locale of locales) writeFileSync(resolve(directory,`locales/lab/${locale}.lgl`),'root = {Plural(value)}\n');
  execFileSync(resolve(compiler),['build'],{cwd:directory,stdio:'pipe'});
  for (const locale of locales) {
    const source=readFileSync(resolve(directory,`generated/locales/${locale}/_runtime.js`),'utf8');
    assert.equal(/BigInt\((?:trimmedFraction|fraction)/.test(source),revision==='before',`${revision}/${locale}`);
    writeFileSync(resolve(directory,`${locale}.js`),`import {lab} from './generated/locales/${locale}/lab.js';export const message=lab.root;`);
  }
  projects.push(directory);
}
const bigint=globalThis.BigInt;
for (const [version,build] of [[version7,vite7],[version8,vite8]]) for (const locale of locales) {
  let expected;
  for (const [index,revision] of ['before','after'].entries()) {
    const directory=projects[index];
    const result=await build({configFile:false,root:directory,logLevel:'silent',
      build:{write:false,minify:true,modulePreload:false,rollupOptions:{
        input:resolve(directory,`${locale}.js`),preserveEntrySignatures:'strict',output:{format:'es'},
      }},
    });
    const chunks=result.output.filter(item=>item.type==='chunk');
    assert.equal(chunks.length,1);assert.deepEqual(chunks[0].imports,[]);assert.deepEqual(chunks[0].dynamicImports,[]);
    const code=chunks[0].code,file=resolve(root,`${version}-${locale}-${revision}.mjs`);
    writeFileSync(file,code);
    const {message}=await import(pathToFileURL(file).href);
    let calls=0;
    globalThis.BigInt=value=>{calls++;return bigint(value);};
    let values;
    try {
      values=['0.01','0.'+'9'.repeat(8191)].map(value=>message(value));
      assert.deepEqual(values,locale==='da'?['one','one']:locale==='lt'?['many','many']:['one','other']);
      assert.deepEqual([message({value:'0.01'}),message({value:'0.'+'9'.repeat(8191)})],values);
    } finally {globalThis.BigInt=bigint;}
    if (index===0) expected=values;else assert.deepEqual(values,expected);
    assert.equal(calls,index===0?4:0);
    console.log(JSON.stringify({version,locale,revision,raw:Buffer.byteLength(code),gzip:gzipSync(code).length,
      brotli:brotliCompressSync(code).length,bigintCalls:calls}));
  }
}
