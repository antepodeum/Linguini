// Maintainer audit: compare complete generated message consumers before/after a revision.
// Requires the installed Vite projects in packages/vite and site, plus Git history.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,writeFileSync} from 'node:fs';
import {resolve,relative,dirname} from 'node:path';
import {Worker} from 'node:worker_threads';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {gzipSync,brotliCompressSync} from 'node:zlib';
import {build as vite7,version as version7} from '../../packages/vite/node_modules/vite/dist/node/index.js';
import {build as vite8,version as version8} from '../../site/node_modules/vite/dist/node/index.js';

const before=process.argv[2];
if(!before) throw new Error('Usage: node tests/support/message-argument-costs.mjs BEFORE_REVISION');
const repository=resolve(dirname(fileURLToPath(import.meta.url)),'../..');
const output=resolve(repository,'target/message-argument-costs');
mkdirSync(output,{recursive:true});
const cases=[
  {name:'currency',fixture:'js-currency-usage',positional:['1.25','1.25','receipt'],named:{value:'1.25',amount:'1.25',mode:'receipt'},calls:12000},
  {name:'callable',fixture:'js-callable-fields',positional:['entry',1],named:{item:'entry',count:1},calls:50000},
];
const programs=[];
console.log(JSON.stringify({node:process.version,before,vite:[version7,version8]}));
for(const [version,build] of [[version7,vite7],[version8,vite8]]) for(const sample of cases){
  const fixture=resolve(repository,'tests/fixtures/golden/snapshots',sample.fixture);
  const modules=[];
  for(const revision of ['before','after']){
    const entry='\0linguini-argument-costs';
    const result=await build({configFile:false,root:repository,logLevel:'silent',plugins:[{
      name:'linguini-argument-costs',enforce:'pre',
      resolveId(id){if(id===entry) return id;},
      load(id){
        if(id===entry) return `export {message} from ${JSON.stringify(resolve(fixture,'standalone.js').replaceAll('\\','/'))};`;
        if(revision==='before'&&id.replaceAll('\\','/').startsWith(fixture.replaceAll('\\','/')+'/')){
          return execFileSync('git',['show',`${before}:${relative(repository,id).replaceAll('\\','/')}`],{cwd:repository,encoding:'utf8'});
        }
      },
    }],build:{write:false,minify:true,modulePreload:false,rollupOptions:{input:entry,preserveEntrySignatures:'strict',output:{format:'es'}}}});
    const chunks=(Array.isArray(result)?result:[result]).flatMap(bundle=>bundle.output).filter(item=>item.type==='chunk');
    assert.equal(chunks.length,1);assert.deepEqual(chunks[0].imports,[]);assert.deepEqual(chunks[0].dynamicImports,[]);
    const code=chunks[0].code;
    const file=resolve(output,`${version}-${sample.name}-${revision}.mjs`);
    writeFileSync(file,code);
    modules.push({file,module:await import(pathToFileURL(file).href)});
    console.log(JSON.stringify({version,name:sample.name,revision,raw:Buffer.byteLength(code),gzip:gzipSync(code).length,brotli:brotliCompressSync(code).length}));
  }
  assert.equal(modules[0].module.message(...sample.positional),modules[1].module.message(...sample.positional));
  assert.equal(modules[0].module.message(sample.named),modules[1].module.message(sample.named));
  const nativeMap=Array.prototype.map;
  try{
    Array.prototype.map=function(){throw new Error('A successful named message call mapped a result array');};
    assert.equal(modules[1].module.message(sample.named),modules[1].module.message(...sample.positional));
  }finally{Array.prototype.map=nativeMap;}
  programs.push({version,sample,files:modules.map(entry=>entry.file)});
}

function timing(file,args,calls,alternateArgs){
  return new Promise((resolve,reject)=>{
    const worker=new Worker(new URL('./generated-message-timing.mjs',import.meta.url),{workerData:{file,args,calls,alternateArgs}});
    worker.once('message',resolve);
    worker.once('error',reject);
    worker.once('exit',code=>{if(code) reject(new Error(`Timing worker exited with ${code}`));});
  });
}
for(const {version,sample,files} of programs) for(const [mode,args,alternate] of [['positional',sample.positional],['named',[sample.named]],['mixed',sample.positional,[sample.named]]]){
  const baseline=await timing(files[0],args,sample.calls,alternate);
  const changed=await timing(files[1],args,sample.calls,alternate);
  console.log(JSON.stringify({version,name:sample.name,mode,calls:sample.calls,beforeMs:baseline.median,afterMs:changed.median,beforeRange:baseline.range,afterRange:changed.range}));
}
