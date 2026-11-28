// Run a compiled consumer in a fresh VM, without the parent's operation probes or JIT feedback.
import assert from 'node:assert/strict';
import {performance} from 'node:perf_hooks';
import {parentPort,workerData} from 'node:worker_threads';
import {pathToFileURL} from 'node:url';

const {file,args,alternateArgs,calls}=workerData;
const variants=[args,alternateArgs??args];
const {message}=await import(pathToFileURL(file).href);
let sink=0;
for(let index=0;index<50000;index++) sink+=message(...variants[index&1]).length;
const samples=[];
for(let batch=0;batch<7;batch++){
  const start=performance.now();
  for(let index=0;index<calls;index++) sink+=message(...variants[index&1]).length;
  samples.push(performance.now()-start);
}
assert.ok(sink>0);
samples.sort((a,b)=>a-b);
parentPort.postMessage({median:samples[samples.length>>1],range:[samples[0],samples.at(-1)]});
