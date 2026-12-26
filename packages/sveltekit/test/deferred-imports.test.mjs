import assert from 'node:assert/strict';
import {mkdtemp,writeFile,mkdir,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
import {createRequire} from 'node:module';
import test from 'node:test';
import {build,parseAst} from 'vite';
import {projectDeferredReads} from '../dist/build/deferred-projection.js';
import {clientEntry} from '../dist/build/client-entry.js';
import {deferredImports} from '../dist/build/deferred-imports.js';
import {planDeferredCoverage,hasPreparedDeferredRoutes} from '../dist/build/deferred-payloads.js';
import {sharedPreparedRoutes} from '../dist/build/prepared-routes.js';

test('late deferred preparation preserves shaking, evaluation order, cached imports, and live namespaces', async context => {
  const root = await mkdtemp(path.join(tmpdir(),'linguini-kit-deferred-'));
  context.after(() => rm(root,{recursive:true,force:true}));
  context.after(() => {delete globalThis.__linguiniDeferredTest;});
  const directory = path.join(root,'generated/client-optimized');
  await mkdir(directory,{recursive:true});
  await writeFile(path.join(root,'package.json'),' {"type":"module"}');
  const application = path.join(directory,'app.js');
  const target = path.join(directory,'lazy.js');
  await writeFile(target,`globalThis.__linguiniDeferredTest.events.push('evaluate:' + globalThis.__linguiniDeferredTest.message);
    export const render = () => globalThis.__linguiniDeferredTest.message;
    export const debug = () => 'FORBIDDEN';
    export let counter = 0; export function bump(){ counter++; }`);
  for (const namespace of [false,true]) {
    const state = {locale:'fr',events:[],message:undefined,wait:Promise.resolve()};
    globalThis.__linguiniDeferredTest = state;
    let plan;
    await writeFile(application,namespace
      ? 'export function action(){return import("./lazy.js");}'
      : 'export async function action(){const {render}=await import("./lazy.js");return render();}');
    const result = await build({
      configFile:false,root,logLevel:'silent',
      plugins:[clientEntry(async () => {
        plan = {pages:{},deferred:{[target]:{'/':{fr:{file:'assets/messages/group/fr.js',messages:['title']}}}}};
        return `export const __linguiniLocale = () => globalThis.__linguiniDeferredTest.locale;
          export async function __linguiniPrepare(routes,getLocale){
            const state = globalThis.__linguiniDeferredTest;
            state.events.push('prepare:' + getLocale());
            state.directory = routes['/'];
            await state.wait;
            state.message = getLocale().toUpperCase();
          }`;
      }),deferredImports(() => plan)],
      build:{write:true,minify:true,sourcemap:true,manifest:true,
        rollupOptions:{input:{app:application},preserveEntrySignatures:'strict'}},
    });
    const chunks = result.output.filter(item => item.type === 'chunk');
    assert.equal(chunks.length,2,'preparation must use the app entry without an additional helper chunk');
    if (!namespace) for (const chunk of chunks) assert.doesNotMatch(chunk.code,/FORBIDDEN/);
    const entry = chunks.find(chunk => chunk.isEntry);
    const module = await import(pathToFileURL(path.join(root,'dist',entry.fileName)).href);
    assert.deepEqual(state.events,[],'initial module loading must not prepare or evaluate a lazy action');
    let release;
    state.wait = new Promise(resolve => {release=resolve;});
    const loading = module.action();
    await new Promise(resolve => setImmediate(resolve));
    assert.deepEqual(state.events,['prepare:fr']);
    release();
    const first = await loading;
    assert.deepEqual(state.events,['prepare:fr','evaluate:FR']);
    assert.equal(state.directory,pathToFileURL(path.join(root,'dist/assets/messages/group/')).href);
    state.locale = 'en';
    state.wait = Promise.resolve();
    const second = await module.action();
    assert.deepEqual(state.events,['prepare:fr','evaluate:FR','prepare:en']);
    if (namespace) {
      assert.equal(first,second,'native import namespace identity must survive preparation');
      first.bump();
      assert.equal(second.counter,1,'prepared imports must preserve live export bindings');
      assert.equal(second.render(),'EN');
    } else {
      assert.equal(first,'FR');
      assert.equal(second,'EN');
    }
  }
});

test('nested imports prepare before evaluation through message-bearing or transit-only parents without crossing framework routes', async context => {
  const root = await mkdtemp(path.join(tmpdir(),'linguini-kit-nested-'));
  context.after(() => rm(root,{recursive:true,force:true}));
  context.after(() => {delete globalThis.__linguiniNestedTest;});
  const directory = path.join(root,'generated/client-optimized');
  await mkdir(directory,{recursive:true});
  await writeFile(path.join(root,'package.json'),'{"type":"module"}');
  const application = path.join(directory,'app.js');
  const owner = path.join(directory,'owner.js');
  const unrelated = path.join(directory,'unrelated.js');
  const parent = path.join(directory,'parent.js');
  const child = path.join(directory,'child.js');
  await writeFile(application,'export {route} from "./router.js";');
  await writeFile(path.join(directory,'router.js'),`export const tag = () => globalThis.__linguiniNestedTest.locale;
    export const route = () => import('./owner.js');`);
  await writeFile(owner,`import {tag} from './router.js';
    export async function action(){tag();const {next}=await import('./parent.js');return next;}`);
  await writeFile(unrelated,'export {tag} from "./router.js";');
  await writeFile(parent,`globalThis.__linguiniNestedTest.events.push('evaluate-parent:' + globalThis.__linguiniNestedTest.parent);
    export async function next(){const {render}=await import('./child.js');return render();}`);
  await writeFile(child,`globalThis.__linguiniNestedTest.events.push('evaluate-child:' + globalThis.__linguiniNestedTest.child);
    export const render = () => globalThis.__linguiniNestedTest.parent + '/' + globalThis.__linguiniNestedTest.child;`);
  for (const hasParentMessages of [false,true]) {
    const outDir = `dist/${hasParentMessages ? 1 : 0}`;
    const state = {locale:'fr',events:[],parent:hasParentMessages ? undefined : 'INITIAL',child:undefined};
    globalThis.__linguiniNestedTest = state;
    const payload = group => ({'/owner':{fr:{file:`assets/messages/${group}/fr.js`,messages:[group]}}});
    const plan = {pages:{},deferred:{[child]:payload('child'),...(hasParentMessages ? {[parent]:payload('parent')} : {})},
      deferredImports:{'/owner':[parent,child],'/unrelated':[]}};
    const result = await build({
      configFile:false,root,logLevel:'silent',
      plugins:[clientEntry(async () => `export const __linguiniLocale = () => globalThis.__linguiniNestedTest.locale;
        export async function __linguiniPrepare(routes,getLocale){
          const state=globalThis.__linguiniNestedTest;
          const group=routes['/owner'].includes('/parent/') ? 'parent' : 'child';
          state.events.push('prepare-' + group + ':' + getLocale());
          state[group]=(group + '_' + getLocale()).toUpperCase();
        }`),deferredImports(() => plan,undefined,() => [
          {id:'/owner',entries:[owner]},{id:'/unrelated',entries:[unrelated]},
        ])],
      build:{write:true,outDir,minify:true,manifest:true,sourcemap:true,modulePreload:false,
        rollupOptions:{input:{app:application,owner,unrelated},preserveEntrySignatures:'strict'}},
    });
    const chunk = result.output.find(item => item.type === 'chunk' && item.name === 'owner');
    assert.ok(chunk);
    const module = await import(pathToFileURL(path.join(root,outDir,chunk.fileName)).href);
    assert.deepEqual(state.events,[]);
    const next = await module.action();
    const prefix = hasParentMessages ? ['prepare-parent:fr','evaluate-parent:PARENT_FR'] : ['evaluate-parent:INITIAL'];
    assert.deepEqual(state.events,prefix,'loading the parent must not prepare or evaluate the child');
    assert.equal(await next(),(hasParentMessages ? 'PARENT_FR' : 'INITIAL') + '/CHILD_FR');
    assert.deepEqual(state.events,[...prefix,'prepare-child:fr','evaluate-child:CHILD_FR']);
    state.locale = 'en';
    const again = await module.action();
    assert.equal(again,next,'preparation must preserve the cached native function binding');
    assert.equal(await again(),(hasParentMessages ? 'PARENT_EN' : 'INITIAL') + '/CHILD_EN');
    assert.equal(state.events.filter(event => event.startsWith('evaluate-child')).length,1);
    assert.equal(state.events.filter(event => event.startsWith('evaluate-parent')).length,1);
  }
});

test('unsupported deferred ownership fails instead of widening page delivery', async context => {
  const root = await mkdtemp(path.join(tmpdir(),'linguini-kit-deferred-guard-'));
  context.after(() => rm(root,{recursive:true,force:true}));
  const directory = path.join(root,'generated/client-optimized');
  await mkdir(directory,{recursive:true});
  const application = path.join(directory,'app.js');
  const target = path.join(directory,'lazy.js');
  await writeFile(target,'export const render = () => "lazy message";');
  const plan = {pages:{},deferred:{[target]:{'/owner':{en:{file:'assets/messages/group/en.js',messages:['title']}}}}};
  const capability = async () => 'export const __linguiniLocale = () => "en"; export async function __linguiniPrepare() {}';
  await writeFile(application,'export {render} from "./lazy.js"; export async function action(){const {render}=await import("./lazy.js");return render();}');
  await assert.rejects(build({
    configFile:false,root,logLevel:'silent',
    plugins:[clientEntry(capability),deferredImports(() => plan)],
    build:{write:false,rollupOptions:{input:{app:application},preserveEntrySignatures:'strict'}},
  }),/cannot yet prepare deferred messages through an inlined import/);

  const owner = path.join(directory,'owner.js');
  const unrelated = path.join(directory,'unrelated.js');
  await writeFile(application,'export const application = true;');
  await writeFile(owner,'export {action} from "./shared.js";');
  await writeFile(unrelated,'export {action} from "./shared.js";');
  await writeFile(path.join(directory,'shared.js'),'export async function action(){const {render}=await import("./lazy.js");return render();}');
  await assert.rejects(build({
    configFile:false,root,logLevel:'silent',
    plugins:[clientEntry(capability),deferredImports(() => plan,undefined,() => [
      {id:'/owner',entries:[owner]}, {id:'/unrelated',entries:[unrelated]},
    ])],
    build:{write:false,rollupOptions:{input:{app:application,owner,unrelated},preserveEntrySignatures:'strict'}},
  }),/caller shared with an unrelated page/);

  const preparedPlan={...plan,deferredImports:{'/owner':[target],'/unrelated':[target]}};
  await assert.rejects(build({
    configFile:false,root,logLevel:'silent',
    plugins:[clientEntry(capability),deferredImports(()=>preparedPlan,undefined,()=>[
      {id:'/owner',entries:[owner]},{id:'/unrelated',entries:[unrelated]},
    ])],
    build:{write:false,rollupOptions:{input:{app:application,owner,unrelated},preserveEntrySignatures:'strict'}},
  }),/cannot determine shared deferred caller ownership before chunking/,'missing build-selected route capability must fail before emitting an unbound import');

  const additional=path.join(directory,'additional.js');
  await writeFile(additional,'export async function action(){const {render}=await import("./lazy.js");return render();}');
  const incomplete={pages:{},deferred:{[target]:{'/additional':plan.deferred[target]['/owner']}},
    deferredImports:{'/additional':[target],'/prepared':[target]}};
  await assert.rejects(build({
    configFile:false,root,logLevel:'silent',
    plugins:[clientEntry(capability),deferredImports(()=>incomplete,undefined,()=>[
      {id:'/prepared',entries:[owner]},{id:'/unknown',entries:[unrelated]},{id:'/additional',entries:[additional]},
    ])],
    build:{write:false,manifest:true,rollupOptions:{input:{app:application,owner,unrelated,additional},preserveEntrySignatures:'strict'}},
  }),/caller shared with an unrelated page/,'a prepared record must not hide an unknown page in the same caller');

  await writeFile(target,'export const render=()=>"one";export const other=()=>"two";');
  await writeFile(application,'export function action(){return import("./lazy.js");}');
  const opaque={pages:{},deferred:{},deferredVariants:{[target]:{'/owner':[
    {exports:['render'],payloads:{en:{file:'assets/one/en.js',messages:['one']}}},
    {exports:['other'],payloads:{en:{file:'assets/two/en.js',messages:['two']}}},
  ]}}};
  await assert.rejects(build({configFile:false,root,logLevel:'silent',
    plugins:[clientEntry(capability),deferredImports(()=>opaque)],
    build:{write:false,modulePreload:false,rollupOptions:{input:{app:application},preserveEntrySignatures:'strict'}},
  }),/cannot determine call-site exports/,'opaque emitted imports cannot select a union of distinct payloads');
});

test('preload projections preserve delayed reads, method receivers and namespace escapes',()=>{
  const input="const ns=await import('./lazy.js');";
  const project=body=>projectDeferredReads({parse:parseAst},`async function load(){${body}}`);
  for(const tail of ['return ns.title','const copy=ns;return (copy.title);','const a=ns,b=a;return b.title;']) {
    const result=project(input+tail);
    assert.match(result.code,/const \{title: ns\} = await import\('\.\/lazy.js'\); return ns;/);
    assert.ok(result.map.mappings);
    parseAst(result.code);
  }
  for(const tail of [
    'return ns;', 'return ns.title();', 'return ns[key];', 'return ()=>ns.title;',
    'const alias=other;return alias.title;', 'const copy=ns;await wait();return copy.title;',
    'const copy=ns, use=consume(ns);return copy.title;', '/* keep */return ns.title;',
    'return ns.__proto__;', 'return [ns.title,ns.other];',
  ]) assert.equal(project(input+tail),undefined,tail);
});

test('export variants prepare exact remaining payloads and preserve cached module state', async context=>{
  const documentDescriptor=Object.getOwnPropertyDescriptor(globalThis,'document');
  Object.defineProperty(globalThis,'document',{configurable:true,value:{getElementsByTagName:()=>[],querySelector:()=>null,createElement:()=>({}),head:{appendChild(){}}}});
  context.after(()=>{if(documentDescriptor)Object.defineProperty(globalThis,'document',documentDescriptor);else delete globalThis.document;});
  for(const preload of [false,true]) {
    for(const prepared of [['a','b'],['a'],[],['a','c']]) {
      await verifyExportVariants(context,preload,prepared);
    }
    await verifyExportVariants(context,preload,[],{mixed:true});
    await verifyExportVariants(context,preload,[],{siblings:true});
    await verifyExportVariants(context,preload,['a','b'],{splitParent:true});
    await verifyExportVariants(context,preload,['a','b'],{splitParent:true,cycle:true});
    await verifyExportVariants(context,preload,['a','b','c'],{direct:true});
    await verifyExportVariants(context,preload,['a','b'],{direct:true});
    await verifyExportVariants(context,preload,['a','b'],{direct:true,chain:true});
    await verifyExportVariants(context,preload,['a','b'],{direct:true,chain:true,splitSupplier:true});
  }
});

async function verifyExportVariants(context,preload,prepared,{splitParent=false,cycle=false,direct=false,chain=false,splitSupplier=false,mixed=false,siblings=false}={}) {
  const root=await mkdtemp(path.join(tmpdir(),'linguini-kit-parent-variants-'));
  context.after(()=>rm(root,{recursive:true,force:true}));
  context.after(()=>{delete globalThis.__linguiniVariantsTest;});
  await writeFile(path.join(root,'package.json'),'{"type":"module"}');
  const directory=path.join(root,'generated/client-optimized');
  await mkdir(directory,{recursive:true});
  const application=path.join(directory,'app.js');
  const owner=path.join(directory,'owner.js');
  const parent=path.join(directory,'parent.js');
  const child=path.join(directory,'child.js');
  const virtual=name=>'virtual:linguini/message/'+Buffer.from(name).toString('hex');
  await writeFile(application,"export const route=()=>import('./owner.js');");
  const outer=path.join(directory,'outer.js');
  const loadParent="const {render,getOne,getTwo}=await import('./parent.js');return {render,getOne,getTwo};";
  if(chain) await writeFile(outer,`import {message as b} from ${JSON.stringify(virtual('b'))};
    export async function open(){b();${loadParent}}`);
  await writeFile(owner,splitParent
    ? `export async function first(){const {getOne}=await import('./parent.js');return getOne();}
       export async function second(){const {getTwo}=await import('./parent.js');return getTwo();}`
    : `export async function parent(){${chain?"const {open}=await import('./outer.js');return open();":loadParent}}
       ${splitSupplier?`export async function middle(){${loadParent}}`:''}
       ${splitSupplier?"export async function direct(){const ns=await import('./child.js');const copy=ns;return copy.one;}":
         direct?"export async function direct(){const {one}=await import('./child.js');return one;}":''}`);
  const local=chain&&!splitSupplier?['a']:prepared;
  const parentImports=local.map(name=>`import {message as ${name}} from ${JSON.stringify(virtual(name))};`).join('\n');
  const parentValue=local.length?local.map(name=>`${name}()`).join('+"/"+'):'""';
  const second=siblings?'sibling.js':'child.js';
  const firstRead=mixed
    ? "const ns=await import('./child.js'),copy=ns;return copy.default;"
    : "const {one}=await import('./child.js');return one;";
  await writeFile(parent,splitParent ? `${parentImports}
    export async function getOne(){a();const {one}=await import('./child.js');return one;}
    export async function getTwo(){b();const {two}=await import('./child.js');return two;}`
    : `${parentImports}
    globalThis.__linguiniVariantsTest.events.push('parent:'+(${parentValue}));
    export const render=()=>${parentValue};
    export async function getOne(){${firstRead}}
    export async function getTwo(){const {two}=await import('./${second}');return two;}`);
  if(siblings) {
    await writeFile(path.join(directory,'counter.js'),'let calls=0;export function count(){return ++calls;}');
    await writeFile(path.join(directory,second),`import {count} from './counter.js';
      import {message as b} from ${JSON.stringify(virtual('b'))};
      import {message as c} from ${JSON.stringify(virtual('c'))};
      export const two=()=>b()+'/'+c()+':'+count();`);
  }
  await writeFile(child,`import {message as a} from ${JSON.stringify(virtual('a'))}; import {message as b} from ${JSON.stringify(virtual('b'))}; import {message as c} from ${JSON.stringify(virtual('c'))};
    globalThis.__linguiniVariantsTest.events.push('child:'+c());
    ${siblings?"import {count} from './counter.js';":"let calls=0;function count(){return ++calls;}"}
    export ${mixed?'default ':''}function one(revisit){
      ${cycle?"if(revisit) return import('./parent.js').then(({getOne})=>getOne());":""}
      ${chain?'b();':''}
      return a()+'/'+c()+':'+count();
    }
    export const two=()=>b()+'/'+c()+':'+count();
    export {message as debug} from ${JSON.stringify(virtual('unused'))};`);
  const messages=new Map();
  for (const name of ['a','b','c','unused']) {
    const locales=new Map();
    for (const locale of ['en','fr']) {
      const file=path.join(root,`${name}-${locale}.js`);
      await writeFile(file,`export const message=()=>${JSON.stringify(name==='unused'?'FORBIDDEN_PAYLOAD':name+':'+locale)};`);
      locales.set(locale,{module:file});
    }
    messages.set(name,{locales});
  }
  const ids=new Map([...messages.keys()].sort().map((name,index)=>[name,index]));
  const viteEntry=pathToFileURL(createRequire(import.meta.url).resolve('@antepodeum/linguini-vite'));
  const {compilePageBundles}=await import(new URL('./page-payloads.js',viteEntry));
  const pages=[{id:'/owner',entries:[owner]}];
  let plan, coverage;
  const result=await build({configFile:false,root,logLevel:'silent',plugins:[{
    name:'variant-message-facades',
    resolveId(id){if(id.startsWith('virtual:'))return '\0'+id;},
    load(id){
      if(!id.startsWith('\0virtual:linguini/message/'))return;
      const name=Buffer.from(id.split('/').at(-1),'hex').toString('utf8');
      if(name==='unused')return 'export function message(){throw Error("FORBIDDEN_FACADE");}';
      return `export function message(){const state=globalThis.__linguiniVariantsTest;const value=state.messages.get(state.locale)?.[${ids.get(name)}];if(!value)throw Error('unprepared ${name}');return value();}`;
    },
  },clientEntry(async compiler=>{
    plan=await compilePageBundles(compiler,pages,{messages,baseLocale:'en',effectiveLocales:['en','fr']},
      {root,deferredVariants:true,deferredRemainders:true,build:{target:'es2022',minify:true,assetsDir:'assets'}});
    coverage=planDeferredCoverage(plan);
    return `export const __linguiniLocale=()=>globalThis.__linguiniVariantsTest.locale;
      const pending=new Map(),ready=new Set();
      export function __linguiniRecords(route,locale,keys){
        const messages=globalThis.__linguiniVariantsTest.messages.get(locale);
        return route==='/owner'&&messages&&keys.every(key=>Object.hasOwn(messages,key));
      }
      export function __linguiniCovered(lists,locale){
        return lists['/owner']?.some(directory=>ready.has(directory+locale+'.js'));
      }
      export async function __linguiniPrepare(routes,getLocale,covering){
        const locale=getLocale(),href=routes['/owner']+locale+'.js';
        if(covering && __linguiniCovered(covering,locale))return;
        if(!pending.has(href)){
          const state=globalThis.__linguiniVariantsTest;
          state.requests.push(href);
          pending.set(href,import(/* @vite-ignore */href).then(({messages})=>{
            const current=state.messages.get(locale)??{};
            Object.assign(current,messages);state.messages.set(locale,current);ready.add(href);
          }));
        }
        await pending.get(href);
      }`;
  }),deferredImports(()=>plan,undefined,()=>pages,()=>coverage)],
    build:{write:true,minify:true,manifest:true,sourcemap:true,modulePreload:preload,
      rollupOptions:{input:{app:application,owner},preserveEntrySignatures:'strict'}},
  });
  assert.deepEqual(Object.keys(plan.pages),[],'no initial message demand means no initial locale payload');
  const overlap=!prepared.length;
  assert.equal(Boolean(coverage),direct||prepared.length===1||overlap);
  const sharedCoverage=planDeferredCoverage({...plan,deferred:{...plan.deferred,extra:{'/other':{en:{file:'assets/other/en.js',messages:['a']}}}}});
  assert.deepEqual(sharedCoverage,coverage,'an unrelated page neither supplies nor disables coverage');
  const needed={one:chain?['a','b','c']:['a','c'].filter(name=>direct||!prepared.includes(name)),two:['b','c'].filter(name=>!prepared.includes(name))};
  const payload=(name,locale)=>{
    if(siblings&&name==='two')return plan.deferred[path.join(directory,second)]['/owner'][locale];
    const variants=plan.deferredVariants?.[child]?.['/owner'];
    const binding=mixed&&name==='one'?'default':name;
    return variants?variants.find(variant=>variant.exports[0]===binding).payloads[locale]:plan.deferred[child]?.['/owner'][locale];
  };
  for(const locale of ['fr','en']) {
    if(splitParent) {
      const variants=plan.deferredVariants[parent]['/owner'];
      assert.deepEqual(variants.find(item=>item.exports[0]==='getOne').payloads[locale].messages,['a']);
      assert.deepEqual(variants.find(item=>item.exports[0]==='getTwo').payloads[locale].messages,['b']);
    } else if(local.length) assert.deepEqual(plan.deferred[parent]['/owner'][locale].messages,local);
    else assert.equal(plan.deferred[parent],undefined,'transit parent emits no empty payload');
    if(chain) assert.deepEqual(plan.deferred[outer]['/owner'][locale].messages,['b']);
    for(const name of ['one','two']) {
      if(needed[name].length) assert.deepEqual(payload(name,locale).messages,needed[name]);
      else assert.equal(payload(name,locale),undefined,'an already prepared call emits no additional asset');
    }
  }
  const parents=splitParent||chain?prepared.map(name=>[name]):[prepared];
  const reverse=direct&&!chain&&!prepared.includes('c');
  const alternatives=splitSupplier?[['a','b'],['a','c']]:chain?[['a','c'],['b','c']]:overlap?[['a'],['b']]:reverse?[['b']]:[];
  const groups=new Set([...parents,...Object.values(needed),...alternatives].filter(names=>names.length).map(names=>JSON.stringify(names)));
  assert.equal(result.output.filter(item=>item.type==='asset'&&/^assets\/linguini\/.*\.js$/.test(item.fileName)).length,groups.size*2);
  for(const chunk of result.output.filter(item=>item.type==='chunk'))assert.doesNotMatch(chunk.code,/FORBIDDEN_FACADE|FORBIDDEN_PAYLOAD/);
  const state={locale:'fr',events:[],requests:[],messages:new Map()};
  globalThis.__linguiniVariantsTest=state;
  const entry=result.output.find(item=>item.type==='chunk'&&item.facadeModuleId===owner);
  const module=await import(pathToFileURL(path.join(root,'dist',entry.fileName)).href);
  assert.deepEqual(state.requests,[]);
  assert.deepEqual(state.events,[]);
  if(splitParent) {
    const one=await module.first();
    assert.equal(one(),'a:fr/c:fr:1');
    if(cycle) assert.equal(await one(true),one,'a circular import returns the same live binding');
    assert.equal(state.requests.length,2);
    assert.deepEqual(Object.keys(state.messages.get('fr')),['0','2']);
    const two=await module.second();
    assert.equal(two(),'b:fr/c:fr:2');
    assert.equal(await module.first(),one);
    assert.equal(state.requests.length,3,'both selections share just the child payload');
    state.locale='en';
    assert.equal(await module.second(),two);
    assert.equal(two(),'b:en/c:en:3');
    assert.deepEqual(Object.keys(state.messages.get('en')),['1','2']);
    assert.equal(state.requests.length,5);
    assert.deepEqual(state.events,['child:c:fr']);
    return;
  }
  const first=await module.parent();
  assert.equal(first.render(),local.map(name=>name+':fr').join('/'));
  assert.deepEqual(state.events,['parent:'+local.map(name=>name+':fr').join('/')]);
  assert.equal(Boolean(state.messages.get('fr')?.[ids.get('c')]),prepared.includes('c'),'parent preparation retains only its exact message set');
  let one,two;
  const order=prepared.length===1?['two','one']:['one','two'];
  for(const name of order) {if(name==='one')one=await first.getOne();else two=await first.getTwo();}
  assert.equal(one(),'a:fr/c:fr:1');
  assert.equal(two(),'b:fr/c:fr:2');
  assert.equal(await first.getOne(),one,'repeated imports retain the native binding');
  if(direct) {
    assert.equal(await module.direct(),one);
    const complete=prepared.includes('c');
    const requests=(chain?[outer,parent]:[parent]).map(id=>plan.deferred[id]['/owner'].fr);
    if(splitSupplier) {
      const partial=plan.deferredRemainders['/owner'].find(choice=>choice.full.fr.file===requests[1].file);
      assert.deepEqual(partial.remaining.fr.messages,['a']);
      requests[1]=partial.remaining.fr;
    }
    if(!complete) {
      const alternative=plan.deferredRemainders['/owner'].find(choice=>choice.remaining.fr.file===payload('two','fr').file);
      assert.deepEqual(alternative.remaining.fr.messages,['c']);
      assert.equal(alternative.remaining.fr.file,payload('two','fr').file);
      requests.push(alternative.remaining.fr);
    }
    assert.deepEqual(state.requests,requests.map(record=>pathToFileURL(path.join(root,'dist',record.file)).href),
      'the child only requests the records missing from its parent');
    state.locale='en';
    assert.equal(await module.direct(),one);
    assert.equal(one(),'a:en/c:en:3');
    assert.deepEqual(Object.keys(state.messages.get('en')),chain?['0','1','2']:['0','2']);
    assert.equal(state.requests.length,requests.length+1,'a direct path fetches just the selected child');
    assert.equal(state.requests.at(-1),pathToFileURL(path.join(root,'dist',payload('one','en').file)).href);
    if(reverse) {
      const remaining=plan.deferredRemainders['/owner'].find(choice=>choice.full.en.file===plan.deferred[parent]['/owner'].en.file);
      assert.deepEqual(remaining.remaining.en.messages,['b']);
      assert.equal((await module.parent()).render(),'a:en/b:en');
      assert.equal(state.requests.length,requests.length+2);
      assert.equal(state.requests.at(-1),pathToFileURL(path.join(root,'dist',remaining.remaining.en.file)).href);
    }
    return;
  }
  state.locale='en';
  const next=await module.parent();
  assert.equal(next.render,first.render);
  assert.equal(next.render(),prepared.map(name=>name+':en').join('/'));
  assert.equal(Boolean(state.messages.get('en')?.[ids.get('c')]),prepared.includes('c'));
  if(overlap) assert.equal(await next.getTwo(),two);
  assert.equal(await next.getOne(),one);
  assert.equal(one(),'a:en/c:en:3','export variants retain shared module state after locale changes');
  if(overlap) assert.equal(two(),'b:en/c:en:4');
  assert.deepEqual(state.events,['parent:'+local.map(name=>name+':fr').join('/'),'child:c:fr'],'module initialization runs once');
  const expected=[];
  for(const locale of ['fr','en']) {
    const selected=prepared.length?[plan.deferred[parent]['/owner'][locale]]:[];
    const covered=new Set(prepared);
    for(const name of locale==='fr'?order:overlap?['two','one']:['one']) {
      if(needed[name].every(message=>covered.has(message)))continue;
      const full=payload(name,locale);
      if(overlap&&covered.has('c')) {
        const choice=plan.deferredRemainders['/owner'].find(choice=>choice.full[locale].file===full.file);
        assert.deepEqual(choice.supplied,[ids.get('c')]);
        assert.deepEqual(choice.remaining[locale].messages,[name==='one'?'a':'b']);
        selected.push(choice.remaining[locale]);
      } else selected.push(full);
      for(const message of needed[name])covered.add(message);
    }
    for(const value of selected) {
      const href=pathToFileURL(path.join(root,'dist',value.file)).href;
      if(!expected.includes(href))expected.push(href);
    }
  }
  assert.deepEqual(state.requests,expected,'only selected additional sets load, with cached repeated calls and native module identity');
}


test('shared callers use initial messages on prepared pages and selected payloads on additional pages', async context => {
  for(const shared of [false,true]) await verifyPreparedShared(context,shared);
});

async function verifyPreparedShared(context,shared) {
  const root=await mkdtemp(path.join(tmpdir(),'linguini-kit-prepared-shared-'));
  context.after(()=>rm(root,{recursive:true,force:true}));
  context.after(()=>{delete globalThis.__linguiniPreparedShared;});
  await writeFile(path.join(root,'package.json'),' {"type":"module"}');
  const directory=path.join(root,'generated/client-optimized');
  await mkdir(directory,{recursive:true});
  const file=name=>path.join(directory,name+'.js');
  const virtual='virtual:linguini/message/'+Buffer.from('title').toString('hex');
  await writeFile(file('app'),'export const routes=[()=>import("./additional.js"),()=>import("./prepared.js")];');
  await writeFile(file('additional'),`export {action} from './${shared?'shared':'additional-action'}.js';`);
  await writeFile(file('prepared'),`import {message} from ${JSON.stringify(virtual)};export const initial=()=>message();export {action} from './${shared?'shared':'prepared-action'}.js';`);
  for(const name of shared?['shared']:['additional-action','prepared-action']) {
    await writeFile(file(name),'export async function action(){const {render}=await import("./lazy.js");return render;}');
  }
  await writeFile(file('lazy'),`import {message} from ${JSON.stringify(virtual)};globalThis.__linguiniPreparedShared.evaluations++;let calls=0;export const render=()=>message()+':'+(++calls);`);
  const messages=new Map([['title',{locales:new Map()}]]);
  for(const locale of ['en','fr']) {
    const source=path.join(root,locale+'.js');
    await writeFile(source,`export const message=()=>${JSON.stringify(locale.toUpperCase())};`);
    messages.get('title').locales.set(locale,{module:source});
  }
  const pages=[{id:'/additional',entries:[file('additional')]},{id:'/prepared',entries:[file('prepared')]}];
  const viteEntry=pathToFileURL(createRequire(import.meta.url).resolve('@antepodeum/linguini-vite'));
  const {compilePageBundles}=await import(new URL('./page-payloads.js',viteEntry));
  let plan;
  let queries=0;
  const result=await build({configFile:false,root,logLevel:'silent',plugins:[{
    name:'prepared-shared-facades',resolveId(id){if(id===virtual)return '\0'+id;},load(id){if(id==='\0'+virtual)return 'export function message(){const state=globalThis.__linguiniPreparedShared;return state.values[0]();}';},
  },clientEntry(async compiler=>{
    plan=await compilePageBundles(compiler,pages,{messages,baseLocale:'en',effectiveLocales:['en','fr']},{root,build:{target:'es2022',minify:true,assetsDir:'assets'}});
    assert.equal(sharedPreparedRoutes(compiler,pages,plan),shared,'only shared source callers need the optional route query');
    return `export const __linguiniLocale=()=>globalThis.__linguiniPreparedShared.locale;
      ${shared?"export function __linguiniPrepared(routes){const state=globalThis.__linguiniPreparedShared;return Object.hasOwn(routes,state.route)&&routes[state.route]===false;}":''}
      export async function __linguiniPrepare(routes,getLocale){
        const state=globalThis.__linguiniPreparedShared,directory=routes[state.route];
        if(typeof directory!=='string')throw Error('unprepared route must not import');
        const href=directory+getLocale()+'.js';state.requests.push(href);
        state.values=(await import(/* @vite-ignore */href)).messages;
      }`;
  }),deferredImports(()=>plan,undefined,()=>pages),{
    name:'prepared-import-evidence',
    generateBundle(_options,bundle) {
      for(const chunk of Object.values(bundle)) {
        if(chunk.type!=='chunk') continue;
        queries+=this.parse(chunk.code).body.filter(statement=>statement.type==='ImportDeclaration')
          .flatMap(statement=>statement.specifiers)
          .filter(specifier=>specifier.type==='ImportSpecifier'&&specifier.imported.name==='__linguiniPrepared').length;
      }
    },
  }],build:{write:true,minify:true,manifest:true,modulePreload:false,
    rollupOptions:{input:{app:file('app'),additional:file('additional'),prepared:file('prepared')},preserveEntrySignatures:'strict'}}});
  assert.equal(queries,shared?1:0,'separate page callers keep native imports without optional route checks');
  assert.equal(hasPreparedDeferredRoutes(plan),true);
  const uniform=[{exports:['render'],payloads:plan.deferred[file('lazy')]['/additional']},{exports:['empty'],payloads:{}}];
  const uniformPlan={...plan,deferred:{},deferredVariants:{[file('lazy')]:{'/additional':uniform,'/prepared':uniform}}};
  assert.equal(hasPreparedDeferredRoutes(uniformPlan),false,'uniformly prepared or additional export selections need no route query');
  assert.equal(sharedPreparedRoutes({getModuleInfo(){throw Error("uniform selections must not traverse source ownership");}},pages,uniformPlan),false);
  assert.equal(hasPreparedDeferredRoutes({...plan,deferredImports:{'/additional':[file('lazy')]}}),false,'one owning page requires no optional route query');
  assert.deepEqual(Object.keys(plan.deferred[file('lazy')]),['/additional']);
  assert.deepEqual(plan.deferredImports['/prepared'],[file('lazy')],'the plan proves this boundary is present even when its messages are initial');
  const manifest=JSON.parse(result.output.find(item=>item.fileName==='.vite/manifest.json').source);
  const load=name=>import(pathToFileURL(path.join(root,'dist',manifest['generated/client-optimized/'+name+'.js'].file)).href);
  const initial=locale=>import(pathToFileURL(path.join(root,'dist',plan.pages['/prepared'][locale].file)).href);
  const state={route:'/prepared',locale:'en',values:(await initial('en')).messages,evaluations:0,requests:[]};
  globalThis.__linguiniPreparedShared=state;
  const prepared=await load('prepared');
  assert.equal(prepared.initial(),'EN');
  const first=await prepared.action();
  assert.equal(first(),'EN:1');
  assert.deepEqual(state.requests,[],'a prepared route uses its initial payload without preparation');
  state.route='/additional';state.values={};
  const additional=await load('additional');
  const next=await additional.action();
  assert.equal(next,first,'shared callers preserve the native function binding across pages');
  assert.equal(next(),'EN:2');
  assert.equal(state.requests.length,1);
  state.route='/prepared';state.locale='fr';state.values=(await initial('fr')).messages;
  assert.equal(await prepared.action(),first);
  assert.equal(first(),'FR:3');
  assert.equal(state.requests.length,1,'a different prepared page locale needs no additional payload');
  assert.equal(state.evaluations,1);
}

test('shared lazy actions use only the covering directories of their active page',async context=>{
  const root=await mkdtemp(path.join(tmpdir(),'linguini-shared-coverage-'));
  context.after(()=>rm(root,{recursive:true,force:true}));
  context.after(()=>{delete globalThis.__linguiniSharedCoverage;});
  const directory=path.join(root,'generated/client-optimized');
  await mkdir(directory,{recursive:true});
  await writeFile(path.join(root,'package.json'),'{"type":"module"}');
  const file=name=>path.join(directory,name+'.js');
  await writeFile(file('app'),"export const routes=[()=>import('./one.js'),()=>import('./two.js')];");
  for (const route of ['one','two']) await writeFile(file(route),"export * from './shared.js';");
  await writeFile(file('shared'),`
    export const wide=()=>import('./wide.js');
    export const small=()=>import('./small.js');
    export const other=()=>import('./other.js');`);
  for (const name of ['small','wide','other']) await writeFile(file(name),`export const name='${name}';`);
  const payload=(name,...messages)=>({fr:{file:`assets/messages/${name}/fr.js`,messages}});
  const pages=['one','two'].map(name=>({id:'/'+name,entries:[file(name)]}));
  const plan={pages:{},deferred:{
    [file('wide')]:{'/one':payload('wide-one','a','b'),'/two':payload('wide-two','b','c')},
    [file('small')]:{'/one':payload('a','a'),'/two':payload('c','c')},
    [file('other')]:{'/one':payload('b','b'),'/two':payload('a','a')},
  }};
  const coverage=planDeferredCoverage(plan);
  assert.deepEqual([...coverage.keys()],['/one','/two']);
  const result=await build({configFile:false,root,logLevel:'silent',plugins:[
    clientEntry(async()=>`export const __linguiniLocale=()=>'fr';
      export function __linguiniCovered(lists){
        const {route,ready}=globalThis.__linguiniSharedCoverage;
        return lists[route]?.some(directory=>ready.has(directory));
      }
      export async function __linguiniPrepare(routes,getLocale,lists){
        const {route,ready,requests}=globalThis.__linguiniSharedCoverage;
        const directory=routes[route];
        requests.push([new URL(directory).pathname.split('/').at(-2),lists?.[route]?.length]);
        ready.add(directory);
      }`),
    deferredImports(()=>plan,undefined,()=>pages,()=>coverage),
  ],build:{write:true,minify:true,manifest:true,modulePreload:false,
    rollupOptions:{input:{app:file('app'),one:file('one'),two:file('two')},preserveEntrySignatures:'strict'}}});
  for (const route of ['one','two']) {
    const state={route:'/'+route,ready:new Set(),requests:[]};
    globalThis.__linguiniSharedCoverage=state;
    const entry=result.output.find(item=>item.type==='chunk'&&item.facadeModuleId===file(route));
    const actions=await import(pathToFileURL(path.join(root,'dist',entry.fileName)).href);
    assert.equal((await actions.wide()).name,'wide');
    assert.equal((await actions.small()).name,'small');
    assert.equal((await actions.other()).name,'other');
    assert.deepEqual(state.requests,route==='one'?[['wide-one',undefined]]:[['wide-two',undefined],['a',undefined]]);
  }
});
