// Execute complete mixed Gregorian/ISO consumers using the native compiler and Vite.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {gzipSync,brotliCompressSync} from 'node:zlib';
import {build as vite7,version as version7} from '../../packages/vite/node_modules/vite/dist/node/index.js';
import {build as vite8,version as version8} from '../../site/node_modules/vite/dist/node/index.js';

const compiler=process.argv[2];
if (!compiler) throw Error('Usage: node tests/support/date-calendar-costs.mjs COMPILER_BINARY');
const repository=resolve(dirname(fileURLToPath(import.meta.url)),'../..');
const weekdays=process.argv[3]==='weekdays';
const sharing=process.argv[3]==='offset-sharing';
const offsets=process.argv[3]==='offsets'||sharing;
const fixtureName=weekdays?'date-weekdays':sharing?'date-offset-sharing':offsets?'date-offsets':'date-iso';
const root=resolve(repository,'target',weekdays?'date-weekday-costs':sharing?'date-offset-sharing-costs':offsets?'date-offset-costs':'date-calendar-costs');
const fixture=resolve(repository,'tests/fixtures/codegen',fixtureName);
const {cases}=JSON.parse(readFileSync(resolve(repository,'tests/fixtures/codegen',(weekdays?'date-weekdays':offsets?'date-offsets':'date-iso')+'.json'),'utf8'));
const locales=weekdays?['en','fr','ar-EG','ff-Adlm']:offsets?['en','fr','gd','ar-EG']:['en','gd','gd-u-rg-uszzzz','en-US-u-fw-sun'];
rmSync(root,{recursive:true,force:true});
mkdirSync(resolve(root,'schema'),{recursive:true});
mkdirSync(resolve(root,'locales/lab'),{recursive:true});
writeFileSync(resolve(root,'package.json'),'{"type":"module"}');
writeFileSync(resolve(root,'linguini.toml'),`[project]\nname="calendar-costs"\ndefault_locale="en"\nlocales=${JSON.stringify(locales)}\n[paths]\nschema="schema"\nlocale="locales"\n[targets.ts]\nout="generated"\n`);
writeFileSync(resolve(root,'schema/lab.lgs'),readFileSync(resolve(fixture,'schema.lgs')));
for (const locale of locales) writeFileSync(resolve(root,`locales/lab/${locale}.lgl`),readFileSync(resolve(fixture,'en.lgl')));
execFileSync(resolve(compiler),['build'],{cwd:root,stdio:'pipe'});
const manifest=JSON.parse(readFileSync(resolve(root,'generated/bundler/manifest.json'),'utf8'));
const selectors=weekdays?[
  {calendar:'gregory',time_zone:'UTC',skeleton:'ee'},
  {calendar:'gregory',time_zone:'UTC',skeleton:'c'},
  {calendar:'iso8601',time_zone:'+05:30',skeleton:'cc'},
]:sharing?Array(3).fill({calendar:'gregory',time_zone:'-08:00',skeleton:'mmss'}):offsets?[
  {calendar:'gregory',time_zone:'+05:30',skeleton:'Hm'},
  {calendar:'buddhist',time_zone:'-00:30',skeleton:'GyyyyMMdd'},
  {calendar:'iso8601',time_zone:'+23:59',skeleton:'yw'},
]:[{calendar:'iso8601',skeleton:'yMMM'},{calendar:'gregory',skeleton:'yMMM'},{calendar:'iso8601',style:'full'}];
for (const locale of locales) {
  const runtime=readFileSync(resolve(root,`generated/locales/${locale}/_runtime.js`),'utf8');
  const dateHelpers=(runtime.match(/function formatDate/g)??[]).length;
  const weekHelpers=(runtime.match(/function getWeekYear\w*\(/g)??[]).length;
  assert.equal(weekHelpers,weekdays||offsets?0:locale==='gd-u-rg-uszzzz'?2:locale==='gd'?1:0);
  const artifact=manifest.messages['lab.root'].locales[locale].module;
  writeFileSync(resolve(root,`${locale}.js`),`export {message} from './generated/${artifact}';`);
  const selected=selectors.map(selector=>cases.find(item=>item.locale===locale&&Object.entries(selector).every(([key,value])=>item.arguments[key]===value)));
  assert.ok(selected.every(Boolean));
  for (const [version,build] of [[version7,vite7],[version8,vite8]]) {
    const result=await build({configFile:false,root,logLevel:'silent',
      build:{write:false,minify:true,modulePreload:false,rollupOptions:{input:resolve(root,`${locale}.js`),preserveEntrySignatures:'strict',output:{format:'es'}}},
    });
    const chunks=result.output.filter(item=>item.type==='chunk');
    assert.equal(chunks.length,1);
    assert.deepEqual(chunks[0].imports,[]);assert.deepEqual(chunks[0].dynamicImports,[]);
    const code=chunks[0].code,file=resolve(root,`${version}-${locale}.mjs`);
    writeFileSync(file,code);
    const {message}=await import(pathToFileURL(file).href);
    for (const [index,sample] of selected[0].samples.entries()) {
      const expected=selected.map(item=>item.samples[index].expected).join('|');
      assert.equal(message(sample.input,sample.input,'receipt'),expected);
      assert.equal(message({primary:sample.input,value:sample.input,mode:'receipt'}),expected);
    }
    let reads=0;
    const getter=weekdays?'getUTCDay':'getUTCFullYear';
    const date=new Date('2021-01-01'),original=date[getter].bind(date);
    date[getter]=()=>{reads++;return original();};
    message(date,date,'receipt');assert.equal(reads,sharing?0:offsets?2:3);
    const failure=new Error('date getter');date[sharing?'getTime':getter]=()=>{throw failure;};
    assert.throws(()=>message(date,date,'receipt'),error=>error===failure);
    assert.throws(()=>message(NaN,0,'receipt'),RangeError);
    console.log(JSON.stringify({version,locale,raw:Buffer.byteLength(code),gzip:gzipSync(code).length,brotli:brotliCompressSync(code).length,dateHelpers,weekHelpers,chunks:1}));
  }
}
