import assert from 'node:assert/strict';
import test from 'node:test';
import {parseAst} from 'vite';
import {analysisImports} from '../src/preload-analysis.js';
import {emittedImports} from '../src/import-demand.js';

test('analysis recognizes owned preload aliases and preserves nested loader effects and export selections',()=>{
  const context={parse:parseAst};
  const dependencies='__VITE_IS_MODERN__?__VITE_PRELOAD__:void 0';
  const header='import {__vitePreload as preload} from "\0vite/preload-helper.js";';
  const source=`${header} export function action(){return preload(async()=>{
    globalThis.effect();
    const {one}=await preload(()=>import('./one.js'),${dependencies},import.meta.url);
    const {two}=await preload(()=>import('./two.js'),${dependencies});
    return [one,two];
  },${dependencies});}`;
  const analyzed=analysisImports(context,source);
  assert.match(analyzed,/globalThis\.effect\(\)/);
  assert.doesNotMatch(analyzed,/return preload\(|await preload\(/);
  assert.deepEqual(emittedImports(context,analyzed).filter(item=>item.dynamic)
    .map(item=>[item.source.value,item.exports]).sort(),[
    ['./one.js',['one']],['./two.js',['two']],
  ]);
  for (const input of [
    source.replace('\0vite/preload-helper.js','./user-helper.js'),
    source.replace('action()','action(preload)'),
    `${header} export const action=()=>preload(()=>import('./one.js'),globalThis.dependencies());`,
    `${header} export const action=()=>preload(()=>import('./one.js'),${dependencies},globalThis.origin());`,
    `${header} export const action=()=>preload(value=>import('./one.js'),${dependencies});`,
  ]) assert.equal(analysisImports(context,input),input);
});
