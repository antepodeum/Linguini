// Execute complete numeric-style consumers, retaining one source fixture for every style.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
import {gzipSync,brotliCompressSync} from 'node:zlib';
import {build as vite7,version as version7} from '../../packages/vite/node_modules/vite/dist/node/index.js';
import {build as vite8,version as version8} from '../../site/node_modules/vite/dist/node/index.js';

const compiler=process.argv[2];
if(!compiler) throw Error('Usage: node tests/support/number-style-costs.mjs COMPILER [STYLES]');
const styles=(process.argv[3]??'percent,permille,scientific,engineering').split(',');
const repository=resolve(dirname(fileURLToPath(import.meta.url)),'../..');
const root=resolve(repository,'target/number-style-costs');
const fixture=resolve(repository,'tests/fixtures/codegen/permille');
const locales=['en','fr','ar-EG','ff-Adlm'];
for(const style of styles) {
  assert.ok(['percent','permille','scientific','engineering'].includes(style));
  const project=resolve(root,style);
  rmSync(project,{recursive:true,force:true});
  mkdirSync(resolve(project,'schema'),{recursive:true});
  mkdirSync(resolve(project,'locales/lab'),{recursive:true});
  writeFileSync(resolve(project,'package.json'),'{"type":"module"}');
  writeFileSync(resolve(project,'linguini.toml'),`[project]\nname="style-costs"\ndefault_locale="en"\nlocales=${JSON.stringify(locales)}\n[paths]\nschema="schema"\nlocale="locales"\n[targets.ts]\nout="generated"\n`);
  for(const [input,output] of [['schema.lgs','schema/lab.lgs'],...locales.map(locale=>['en.lgl',`locales/lab/${locale}.lgl`])]) {
    writeFileSync(resolve(project,output),readFileSync(resolve(fixture,input),'utf8').replaceAll('"permille"',JSON.stringify(style)));
  }
  execFileSync(resolve(compiler),['build'],{cwd:project,stdio:'pipe'});
  const manifest=JSON.parse(readFileSync(resolve(project,'generated/bundler/manifest.json'),'utf8'));
  const {cases}=JSON.parse(readFileSync(resolve(repository,'tests/fixtures/codegen',`${style}-styles.json`),'utf8'));
  for(const locale of locales) {
    const selected=cases.find(item=>item.locale===locale);assert.ok(selected,`${style}/${locale}`);
    const artifact=manifest.messages['lab.root'].locales[locale].module;
    writeFileSync(resolve(project,`${locale}.js`),`export {message} from './generated/${artifact}';`);
    for(const [version,build] of [[version7,vite7],[version8,vite8]]) {
      const result=await build({configFile:false,root:project,logLevel:'silent',build:{write:false,minify:true,modulePreload:false,
        rollupOptions:{input:resolve(project,`${locale}.js`),preserveEntrySignatures:'strict',output:{format:'es'}}}});
      const chunks=result.output.filter(item=>item.type==='chunk');assert.equal(chunks.length,1);
      assert.deepEqual(chunks[0].imports,[]);assert.deepEqual(chunks[0].dynamicImports,[]);
      const code=chunks[0].code,file=resolve(project,`${version}-${locale}.mjs`);writeFileSync(file,code);
      const {message}=await import(pathToFileURL(file).href+'?style='+style);
      for(const sample of selected.samples) {
        const expected=Array(3).fill(sample.expected).join('|');
        assert.equal(message(sample.input,'receipt'),expected);
        assert.equal(message({value:sample.input,mode:'receipt'}),expected);
      }
      let reads=0;message({toString(){reads++;return '1'}},'receipt');assert.equal(reads,3);
      const failure=new Error('caller coercion');assert.throws(()=>message({toString(){throw failure}},'receipt'),error=>error===failure);
      assert.throws(()=>message('bad','receipt'),RangeError);
      assert.doesNotMatch(code,/Intl\.|percentFormats|PercentSymbol|PerMilleSymbol|per_mille_sign/);
      console.log(JSON.stringify({version,style,locale,raw:Buffer.byteLength(code),gzip:gzipSync(code).length,brotli:brotliCompressSync(code).length,
        sha256:createHash('sha256').update(code).digest('hex'),chunks:1}));
    }
  }
}
