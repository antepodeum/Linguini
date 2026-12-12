import assert from 'node:assert/strict';
import test from 'node:test';
import {parseAst} from 'vite';
import {analysisImports} from '../src/preload-analysis.js';
import {assertIndependentReceivers} from '../src/receiver-demand.js';
import {emittedImports} from '../src/import-demand.js';
import {analyzeDeferredImports,linguini} from '../src/index.js';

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


test('linked preload analysis follows only verified helper imports and preserves original spans',()=>{
  const helper=(source,name)=>source==='./preload.js' && name==='_';
  for (const dependencies of ['__VITE_IS_MODERN__?__VITE_PRELOAD__:void 0','__VITE_PRELOAD__']) {
    const body=`/* 🍏 */ import { _ as pre } from './preload.js';
      async function read(){const ns=await pre(()=>import('./child.js'),${dependencies},import.meta.url);
      const copy=ns;return ()=>copy.title}`;
    const read=(code,verify=helper)=>analyzeDeferredImports({parse:parseAst},code,verify)[0];
    const actual=read(body);
    assert.deepEqual(actual.exports,['title']);
    assert.equal(body.slice(actual.start,actual.end),"import('./child.js')");
    assert.equal(read(body,()=>false).exports,undefined);
    assert.equal(read(body.replace('read()','read(pre)')).exports,undefined);
    assert.equal(read(body.replace('_ as','other as')).exports,undefined);
    assert.equal(read(body.replace(dependencies,'arbitrary()')).exports,undefined);
    assert.equal(read(body.replace('()=>import','value=>import')).exports,undefined);
    assert.equal(read(body.replace('import.meta.url','customBase')).exports,undefined);
  }
});

test('deferred export demand recognizes ignored results and finite computed keys conservatively',()=>{
  const context={parse:parseAst};
  const selected=source=>emittedImports(context,source).find(item=>item.dynamic)?.exports;
  for (const callback of [
    '()=>"READY"', 'function(){return "READY";}',
    '()=>{const inner=function(value){return arguments[0];};return inner("READY");}',
  ]) assert.deepEqual(selected(`import('./lazy.js').then(${callback});`),[],callback);
  for (const expression of [
    "import('./lazy.js').then(namespace=>namespace[`render`]())",
    "import('./lazy.js').then(({['render']:render})=>render())",
    "import('./lazy.js').then(({[`render`]:render})=>render())",
    "const {[`render`]:render}=await import('./lazy.js');",
    "const render=(await import('./lazy.js'))[`render`];",
  ]) assert.deepEqual(selected(expression),['render'],expression);
  for (const expression of [
    "import('./lazy.js').then(()=>eval('arguments[0]'))",
    "import('./lazy.js').then(({[globalThis.key]:render})=>render())",
    "import('./lazy.js').then(namespace=>namespace[`render${globalThis.key}`]())",
    "import('./lazy.js').then((...args)=>args[0])",
  ]) assert.equal(selected(expression),undefined,expression);
  for (const callback of [
    'function(){return arguments[0].render();}',
    'function(){return (()=>arguments[0].render())();}',
  ]) assert.throws(()=>selected(`import('./lazy.js').then(${callback})`),/callback arguments/,callback);
});

test('local awaited namespaces retain exactly their proven member reads', () => {
  const selected = (statements, kind='const') => analyzeDeferredImports({parse:parseAst},
    `async function action(){${kind} mod=await import('./lazy.js');${statements}}`)[0].exports;
  assert.deepEqual(selected('return [mod.title,()=>mod["action"]]'), ['action','title']);
  assert.deepEqual(selected('const {title:label}=mod;return label'), ['title']);
  assert.deepEqual(selected('const {title=mod.default}=mod;return title'), ['default','title']);
  assert.equal(selected('const {title,...rest}=mod;return rest'), undefined);
  assert.equal(selected('const {[key]:title}=mod;return title'), undefined);
  assert.equal(selected('const {title}=mod;return [title,mod]'), undefined);
  assert.deepEqual(selected('return 42'), []);
  assert.equal(selected('return mod'), undefined);
  assert.deepEqual(selected('return mod.render()'), ['render']);
  assert.deepEqual(selected('return mod.tag`text`'), ['tag']);
  assert.equal(selected('return mod[choice]'), undefined);
  assert.equal(selected('return eval("mod.title")'), undefined);
  assert.equal(selected('return mod.title','let'), undefined);
  assert.equal(selected('{ const mod=other; run(mod.title); }'), undefined);
  assert.equal(selected('return {mod}'), undefined);
  assert.deepEqual(selected('const copy=mod, second=copy; return [copy.title,()=>second.action()]'), ['action','title']);
  assert.deepEqual(selected('const copy=mod; const {title:label}=copy; return label'), ['title']);
  for (const use of [
    'let copy=mod;return copy.title',
    'const copy=mod;return copy',
    'const copy=mod;return copy[unknown]',
    'const copy=mod;return [copy.title, () => forward(copy)]',
    'const copy=mod;{const copy=other;run(copy.debug)}return copy.title',
    'const copy=mod;return eval("copy.debug")',
  ]) assert.equal(selected(use),undefined,use);
  const top = statements => analyzeDeferredImports({parse:parseAst},
    `const mod=await import('./lazy.js');${statements}`)[0].exports;
  assert.deepEqual(top('export const title=mod.title;'), ['title']);
  assert.equal(top('export {mod as namespace};'), undefined);
  assert.equal(top('export default mod;'), undefined);
  assert.equal(top('export const copy=mod;'), undefined);
  assert.equal(top('const copy=mod;export {copy}'), undefined);
  assert.deepEqual(top('const copy=mod;export const title=copy.title'),['title']);
  const [alias]=emittedImports({parse:parseAst},"import('./lazy.js').then(ns=>{const copy=ns;return copy.render()})");
  assert.deepEqual(alias.exports,['render']);
  assert.deepEqual(alias.receivers,['render']);
});

test('conditional export keys retain each possible receiver and keep unknown alternatives opaque', () => {
  const read = expression => emittedImports({parse:parseAst},expression).find(item=>item.dynamic);
  const key = "a ? 'title' : b ? `hint` : 'title'";
  for (const expression of [
    `import('./lazy.js').then(ns=>ns[${key}]())`,
    `(await import('./lazy.js'))[${key}]()`,
  ]) {
    const access = read(expression);
    assert.deepEqual(access.exports, ['hint','title']);
    assert.deepEqual(access.receivers, ['hint','title']);
  }
  const destructured = read(`const {[${key}]:value}=await import('./lazy.js')`);
  assert.deepEqual(destructured.exports, ['hint','title']);
  assert.deepEqual(destructured.receivers, []);
  assert.equal(read("import('./lazy.js').then(ns=>ns[a?'title':other]())").exports, undefined);
});

test('promise recovery forwards fulfilled namespace demand', () => {
  const selected = code => analyzeDeferredImports({parse:parseAst}, code)[0].exports;
  const load = "import('./lazy.js')";
  const recovered = load + ".catch(onError).finally(cleanup)";
  assert.deepEqual(selected(recovered + ".then(ns => ns.render())"), ['render']);
  assert.deepEqual(selected("const {catch:handler} = await " + recovered), ['catch']);
  assert.deepEqual(selected("(await " + recovered + ").finally"), ['finally']);
  assert.deepEqual(selected("await " + recovered), []);
  assert.equal(selected("export const pending = " + recovered), undefined);
  assert.equal(selected("const {name} = " + load), undefined);
  for (const chain of [".then()",".then(null,recover)",".then(void sideEffect(),recover)",
    ".then(ns=>{const alias=ns, value=alias;return value})",
    ".then(ns=>ns)",".then(function(ns){return ns},recover)",".then(async ns=>ns).finally(cleanup)"]) {
    assert.deepEqual(selected(load + chain + ".then(ns=>ns.title)"), ['title']);
  }
  assert.equal(selected(load + ".then(handler).then(ns=>ns.title)"), undefined);
  assert.equal(selected(load + ".then(ns=>{observe(ns);return ns}).then(ns=>ns.title)"), undefined);
  assert.equal(selected(load + ".then(ns=>{const copy=ns,x=observe(copy);return copy}).then(ns=>ns.title)"), undefined);
  assert.equal(selected("export const pending=" + load + ".then(ns=>ns)"), undefined);
  assert.deepEqual(selected(load + ".then(function*(ns){return ns}).then(generator=>generator.title)"), undefined);
  assert.equal(selected(load + ".unknown()"), undefined);
});

test('chunk projections preserve both chunk and module demand without following arbitrary callbacks',()=>{
  const analyze = handler => analyzeDeferredImports({parse:parseAst},
    `const {getOne:read}=await import('./parent.js').then(${handler});`)[0];
  const projected = analyze('n=>n.p');
  assert.deepEqual(projected.exports,['p']);
  assert.deepEqual(projected.projectedExports,['getOne']);
  for (const handler of ['n=>n[key]','n=>other.p','n=>n.p()','n=>{observe(n);return n.p}']) {
    assert.equal(analyze(handler).projectedExports,undefined,handler);
  }
  assert.equal(analyzeDeferredImports({parse:parseAst},"export const load=()=>import('./parent.js').then(n=>n.p)")[0].projectedExports,undefined);
});

test('published deferred import analysis preserves positioned source and opaque demand',()=>{
  const source='/* 🍏 */ async function action(){const {one}=await import("./one.js");return import("./opaque.js");}';
  const imports=analyzeDeferredImports({parse:parseAst},source);
  assert.deepEqual(imports.map(({source,exports})=>[source,exports]),[['./one.js',['one']],['./opaque.js',undefined]]);
  assert.deepEqual(imports.map(({start,end})=>source.slice(start,end)),['import("./one.js")','import("./opaque.js")']);
  assert.throws(()=>analyzeDeferredImports({parse:()=>({type:'Program',body:[{type:'ImportExpression',source:{type:'Literal',value:'./one.js'}}]})},source),/positioned syntax nodes/);
  for(const setting of ['deferredVariants','deferredRemainders']) {
    for(const value of ['true',1,null]) assert.throws(()=>linguini().api.compilePageBundles({},[],{[setting]:value}),/must be a boolean/);
  }
});

test('linked namespace methods must have a receiver-independent implementation', () => {
  const prefix = 'linguini-page-message:';
  const check = source => assertIndependentReceivers(parseAst(source), [['render']], new Set(['render']), prefix);
  for (const body of [
    'function render(){return function(){return this.value}} var binding0_0=render; export {binding0_0};',
    'export const binding0_0=()=>this;',
    'import {message as read} from "linguini-page-message:61"; export {read as binding0_0};',
    'export {message as binding0_0} from "linguini-page-message:61";',
  ]) assert.doesNotThrow(() => check(body), body);
  for (const body of [
    'function render(x=this.value){return x} export {render as binding0_0};',
    'export const binding0_0=function(){return ()=>this.value};',
    'let api=()=>0; ({api}=replacement); export {api as binding0_0};',
    'export var binding0_0=()=>0; for(binding0_0 of replacements) {}',
    'var binding0_0=()=>0; eval("binding0_0 = other"); export {binding0_0};',
    'const read=()=>0; export {read as binding0_0} from "external";',
  ]) assert.throws(() => check(body), /deferred (?:export|namespace receivers)/, body);
});
