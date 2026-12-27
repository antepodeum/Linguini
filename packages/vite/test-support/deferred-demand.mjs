import assert from 'node:assert/strict';
import {mkdtemp,mkdir,rm,writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import path from 'node:path';
import {pathToFileURL} from 'node:url';

/** Run the same dependency-closure contract against the consuming Vite host. */
export async function verifyDeferredDemand({build,pageMessagePlan,compilePageBundles}) {
  const root = await mkdtemp(path.join(tmpdir(),'linguini-deferred-plan-'));
  try {
    const virtual = name => 'virtual:linguini/message/' + Buffer.from(name).toString('hex');
    const files = {
      'eager.txt':'page data',
      'lazy.txt':'deferred data',
      'shared.js':['first','one','two','unused'].map(name =>
        `import {message as ${name}Message} from ${JSON.stringify(virtual(name))}; export function ${name}(){ return ${name}Message(); }`).join('\n'),
      'one.js':`import {one} from './shared.js'; import {message} from ${JSON.stringify(virtual('effect'))};
        import url from './lazy.txt?url';
        globalThis.effect = message();
        export async function render(){ const {message} = await import('./later.js'); return url + one() + message(); }
        export {unused as debug} from './shared.js'; export async function dead(){ return import('./never.js'); }`,
      'two.js':'export {two as default,unused as debug} from "./shared.js";',
      'never.js':`export {message} from ${JSON.stringify(virtual('never'))};`,
      'later.js':`export {message} from ${JSON.stringify(virtual('later'))};`,
      'entry.js':`import {first} from './shared.js';
        import url from './eager.txt?url';
        export function render(){ return url + first(); }
        export async function one(){ const {render} = await import('./one.js'); return render(); }
        export async function two(){ return (await import('./two.js')).default(); }
        export async function escape(){ return import('./two.js'); }`,
    };
    for (const [name,source] of Object.entries(files)) await writeFile(path.join(root,name),source);
    for (const [escape,target] of [[false,'es2018'],[false,'es2022'],[true,'es2022'],['mixed','es2022']]) {
      let receipt;
      const run = () => build({
        configFile:false,root,logLevel:'silent',
        plugins:[{
          name:'deferred-plan-fixture',
          resolveId(id) {if (id.startsWith('virtual:')) return '\0' + id;},
          load(id) {if (id.startsWith('\0virtual:')) return 'export function message(){ return globalThis.message(); }';},
          async generateBundle() {
            receipt = await pageMessagePlan(this,[{id:path.join(root,'entry.js'),
              exports:(escape === 'mixed' ? ['render','one','two','escape'] : escape ? ['render','one','escape'] : ['render','one','two']).map(name => [name])}],
            {root,build:{target}});
          },
        }],
        build:{write:false,assetsInlineLimit:0,rollupOptions:{input:path.join(root,'entry.js'),preserveEntrySignatures:'strict'}},
      });
      if (escape === 'mixed') {
        await assert.rejects(run,/require different message sets; adapter must enable call-site preparation/);
        continue;
      }
      const {output} = await run();
      const assets = output.filter(file => file.type === 'asset' && file.fileName.endsWith('.txt'));
      assert.equal(assets.length,2);
      const chunks = new Map(output.filter(file => file.type === 'chunk').map(file => [file.fileName,file]));
      const eager = new Set(output.filter(file => file.isEntry).map(file => file.fileName));
      for (const name of eager) {
        for (const dependency of chunks.get(name).imports) eager.add(dependency);
      }
      for (const asset of assets) {
        const owners = output.filter(file => file.type === 'chunk' && file.code.includes(asset.fileName));
        assert.equal(owners.length,1,asset.fileName);
        assert.equal(eager.has(owners[0].fileName),asset.fileName.includes('eager'));
      }
      assert.deepEqual(receipt.messages,['first']);
      assert.deepEqual(receipt.deferred.map(boundary => ({
        id:path.basename(boundary.id),exports:boundary.exports,messages:boundary.messages,deferred:boundary.deferred.map(id => path.basename(id)),
      })),[
        {id:'later.js',exports:[['message']],messages:['later'],deferred:[]},
        {id:'one.js',exports:[['render']],messages:['effect','one'],deferred:['later.js']},
        {id:'two.js',exports:escape ? [['debug'],['default']] : [['default']],
          messages:escape ? ['two','unused'] : ['two'],deferred:[]},
      ]);
    }
    await verifyPromiseConsumers(root,{build,pageMessagePlan,compilePageBundles});
    await verifyPreparedVariants(root,{build,pageMessagePlan,compilePageBundles});
    await verifyLeafVariants(root,{build,pageMessagePlan,compilePageBundles});
  } finally {
    await rm(root,{recursive:true,force:true});
  }
}

async function verifyLeafVariants(root,{build,pageMessagePlan,compilePageBundles}) {
  const virtual=name=>'virtual:linguini/message/'+Buffer.from(name).toString('hex');
  const entry=path.join(root,'leaf-entry.js'),target=path.join(root,'leaf-lazy.js');
  const names=['a','b','detail','init','initial','unused'];
  const child=path.join(root,'leaf-detail.js');
  const messages=new Map();
  for(const name of names) {
    const locales=new Map();
    for(const locale of ['en','fr']) {
      if(name==='b'&&locale==='fr')continue;
      const file=path.join(root,`${name}-leaf-${locale}.js`);
      await writeFile(file,`export const message=()=>${JSON.stringify(name+':'+locale)};`);
      locales.set(locale,{module:file});
    }
    messages.set(name,{locales});
  }
  const childSource=name=>`import {message as prepared} from ${JSON.stringify(virtual(name))};
    import {message as detail} from ${JSON.stringify(virtual('detail'))}; export function render(){return prepared()+detail();}`;

  for(const initialA of [false,true]) for(const initializer of [false,true]) {
    await writeFile(entry,`export {message as initial} from ${JSON.stringify(virtual('initial'))};
      ${initialA?'export {message as prepared} from '+JSON.stringify(virtual('a'))+';':''}
      export async function one(){const {one}=await import('./leaf-lazy.js');return one();}
      export async function two(){const {two}=await import('./leaf-lazy.js');return two();}`);
    const nested=initializer && !initialA;
    if(nested) await writeFile(child,childSource('init'));
    const variant=(name,message,importsChild,childExport)=>importsChild
      ? `import {message as ${message}} from ${JSON.stringify(virtual(message))};
         export async function ${name}(){const {${childExport}}=await import('./leaf-detail.js');return ${message}()+${childExport}();}`
      : `export {message as ${name}} from ${JSON.stringify(virtual(message))};`;
    const source=(one,two,first='render',second='render')=>`${variant('one','a',one,first)}
      ${variant('two','b',two,second)}
      export {message as debug} from ${JSON.stringify(virtual('unused'))};
      ${initializer?'import {message as init} from '+JSON.stringify(virtual('init'))+';globalThis.leafInitialization=init();':''}`;
    await writeFile(target,source(nested,nested));
    let receipt,plan;
    const run=(enabled=true,deferredRemainders=false)=>build({configFile:false,root,logLevel:'silent',plugins:[{
      name:'leaf-variant-demand',
      resolveId(id){if(id.startsWith('virtual:'))return '\0'+id;},
      load(id){if(id.startsWith('\0virtual:'))return 'export function message(){return globalThis.message();}';},
      async generateBundle(){
        const config={root,deferredVariants:enabled,deferredRemainders,build:{target:'es2022',minify:true,assetsDir:'assets'}};
        plan=await pageMessagePlan(this,[entry],config);
        receipt=await compilePageBundles(this,[{id:'/',entries:[entry]}],
          {messages,baseLocale:'en',effectiveLocales:['en','fr']},config);
      },
    }],build:{write:false,rollupOptions:{input:entry,preserveEntrySignatures:'strict'}}});
    await assert.rejects(run(false),/require different message sets/,'adapters must opt in to the call-site protocol');
    const result=await run();
    assert.deepEqual(plan.messages,initialA?['a','initial']:['initial']);
    assert.deepEqual(Object.keys(receipt.deferred),nested?[child]:[],'no union payload may accompany variants');
    const variants=receipt.deferredVariants[target]['/'];
    assert.equal(variants.length,2);
    const assets=new Map(result.output.filter(item=>item.type==='asset').map(asset=>[asset.fileName,asset.source]));
    assert.equal(assets.size,2+(initialA&&!initializer?2:4)+(nested?2:0));
    if(nested) for(const locale of ['en','fr']) {
      const payload=receipt.deferred[child]['/'][locale];
      assert.deepEqual(payload.messages,['detail']);
      const loaded=await import('data:text/javascript;base64,'+Buffer.from(assets.get(payload.file)).toString('base64'));
      assert.deepEqual(Object.keys(loaded.messages),[String(names.indexOf('detail'))]);
      assert.equal(loaded.messages[names.indexOf('detail')](),'detail:'+locale);
    }
    for(const variant of variants) {
      assert.equal(variant.exports.length,1);
      const selected=variant.exports[0]==='one'?'a':'b';
      const expected=[...(initialA&&selected==='a'?[]:[selected]),...(initializer?['init']:[])].sort();
      if(!expected.length)assert.deepEqual(Object.keys(variant.payloads),[],'prepared calls require no locale asset');
      else for(const locale of ['en','fr']) {
        const payload=variant.payloads[locale];
        assert.deepEqual(payload.messages,expected);
        const code=assets.get(payload.file);
        assert.doesNotMatch(code,/unused|\bimport\b/);
        const module=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
        assert.deepEqual(Object.keys(module.messages).sort(),expected.map(name=>String(names.indexOf(name))).sort());
        for(const name of expected)assert.equal(module.messages[names.indexOf(name)](),name+':'+(name==='b'?'en':locale));
      }
    }
    if(nested) {
      // The descendant may also be reached without the export that supplied b.
      await writeFile(child,childSource('b'));
      await assert.rejects(run(),/parent paths supply different messages/);
      const partial=await run(true,true);
      const choices=receipt.deferredRemainders['/'];
      assert.equal(choices.length,3,'one parent difference and both orders of the shared initializer');
      const choice=choices.find(item=>item.supplied.includes(names.indexOf('b')));
      assert.deepEqual(choice.supplied,[names.indexOf('b')],'the parent-only init record is not a child prerequisite');
      const residualAssets=new Map(partial.output.filter(item=>item.type==='asset').map(item=>[item.fileName,item.source]));
      for (const item of choices.filter(item=>item!==choice)) {
        assert.deepEqual(item.supplied,[names.indexOf('init')]);
        const [name]=item.full.en.messages;
        const other=name==='a'?'b':'a';
        assert.deepEqual(item.full.en.messages,[name,'init']);
        assert.deepEqual(item.parent.en.messages,[other,'init']);
        for(const locale of ['en','fr']) {
          const payload=item.remaining[locale];
          assert.deepEqual(payload.messages,[name]);
          const code=residualAssets.get(payload.file);
          assert.doesNotMatch(code,/init:|unused|\bimport\b/);
          const module=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
          assert.deepEqual(Object.keys(module.messages),[String(names.indexOf(name))]);
          assert.equal(module.messages[names.indexOf(name)](),name+':'+(name==='b'?'en':locale));
        }
      }
      for(const locale of ['en','fr']) {
        assert.deepEqual(choice.parent[locale].messages,['b','init']);
        assert.deepEqual(choice.full[locale].messages,['b','detail']);
        assert.deepEqual(choice.remaining[locale].messages,['detail']);
        const code=residualAssets.get(choice.remaining[locale].file);
        const smaller=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
        assert.deepEqual(Object.keys(smaller.messages),[String(names.indexOf('detail'))]);
        assert.equal(smaller.messages[names.indexOf('detail')](),'detail:'+locale);
      }
      // Only two supplies b. Giving it the sole import makes b guaranteed at the child.
      await writeFile(target,source(false,true));
      await run();
      assert.deepEqual(receipt.deferred[child]['/'].fr.messages,['detail']);
      // If only one imports the child instead, b has to arrive with that child.
      await writeFile(target,source(true,false));
      await run();
      assert.deepEqual(receipt.deferred[child]['/'].fr.messages,['b','detail']);
      // Each parent prepares a different message, and each selects its own child export.
      await writeFile(target,source(true,true,'first','second'));
      for (const shared of [true,false]) {
        await writeFile(child,`import {message as a} from ${JSON.stringify(virtual('a'))};
          import {message as b} from ${JSON.stringify(virtual('b'))};
          import {message as detail} from ${JSON.stringify(virtual('detail'))};
          export const first=()=>a()+detail();
          export const second=()=>b()${shared?'+detail()':''};`);
        const linked=await run();
        const assets=new Map(linked.output.filter(item=>item.type==='asset').map(asset=>[asset.fileName,asset.source]));
        assert.equal(assets.size,8,'only the initial, two parent and detail payloads per locale');
        const choices=receipt.deferredVariants[child]?.['/'];
        if(shared) assert.equal(choices,undefined);
        else {
          assert.equal(receipt.deferred[child],undefined);
          assert.deepEqual(Object.keys(choices.find(item=>item.exports[0]==='second').payloads),[]);
        }
        for(const locale of ['en','fr']) {
          const payload=shared?receipt.deferred[child]['/'][locale]:choices.find(item=>item.exports[0]==='first').payloads[locale];
          assert.deepEqual(payload.messages,['detail']);
          const module=await import('data:text/javascript;base64,'+Buffer.from(assets.get(payload.file)).toString('base64'));
          assert.deepEqual(Object.keys(module.messages),[String(names.indexOf('detail'))]);
          assert.equal(module.messages[names.indexOf('detail')](),'detail:'+locale);
        }
      }
    }
  }
}

async function verifyPromiseConsumers(root,{build,pageMessagePlan,compilePageBundles}) {
  await writeFile(path.join(root,'package.json'),'{"type":"module"}');
  const entry=path.join(root,'promise-entry.js');
  const target=path.join(root,'promise-lazy.js');
  const exports='export {one as render,one as arguments,two as default,unused as debug} from "./shared.js";';
  const messages=new Map();
  for (const name of ['one','two','unused']) {
    const module=path.join(root,`${name}-promise.js`);
    await writeFile(module,`export const message=()=>${JSON.stringify(name.toUpperCase())};`);
    messages.set(name,{locales:new Map([['en',{module}]])});
  }
  const all=['one','two','unused'];
  const conditional = "namespace=>namespace[globalThis.__linguiniDemandSelected ? 'render' : 'default']()";
  const classCall = 'namespace=>namespace.renderClass()';
  const localClass = `import {one} from "./shared.js";
    export function renderClass(){
      class Local {
        static { this.read = one; }
        read = () => this.constructor.read();
      }
      return new Local().read();
    }`;
  const cases=[
    ['mod => mod.render()',['one'],'ONE',false,false,undefined,true],
    ['mod => mod.render()',['one'],'ONE',false,false,undefined,'module'],
    [classCall,['one'],'ONE'],
    ['namespace=>namespace.render()',['one'],'ONE',false,false,'.catch(error=>{throw error}).finally(()=>{})'],
    ['namespace=>namespace.render()',['one'],'ONE'],
    ['namespace=>namespace.render()',['one'],'ONE',false,false,'.then(ns=>ns).then(function(ns){return ns})'],
    ['namespace=>namespace.render()',['one'],'ONE',false,false,'.then(ns=>{const copy=ns;return copy})'],
    ['namespace=>{const {render:read}=namespace;return read()}',['one'],'ONE'],
    ['namespace=>{const copy=namespace,alias=copy;return alias.render()}',['one'],'ONE'],
    ['namespace=>{const copy=namespace;return copy}',all,['ONE','TWO','UNUSED']],
    ['namespace=>{const {render:read}=namespace;return read()}',['one'],'ONE',false,false,'.then().then(null,error=>{throw error})'],
    ['({render})=>render()',['one'],'ONE'],
    ['namespace=>namespace["render"]()',['one'],'ONE'],
    ['namespace=>namespace[`render`]()',['one'],'ONE'],
    ['({["render"]:render})=>render()',['one'],'ONE'],
    ['({[`render`]:render})=>render()',['one'],'ONE'],
    ['namespace=>[namespace.render(),namespace.default()]',['one','two'],['ONE','TWO']],
    [conditional,['one','two'],'ONE'],
    ['namespace=>()=>namespace.render()',['one'],'ONE'],
    ['namespace=>namespace',all,['ONE','TWO','UNUSED']],
    ['namespace=>namespace[globalThis.__linguiniDemandSelected]()',all,'UNUSED'],
    ['namespace=>eval("namespace.debug()")',all,'UNUSED'],
    ['function(namespace){return namespace.render();}',['one'],'ONE'],
    ['function(namespace){return namespace.arguments();}',['one'],'ONE'],
    ['function(namespace){return ({arguments:namespace.render()}).arguments;}',['one'],'ONE'],
    ['namespace=>{const inner=function(value){return arguments[0];};return inner(namespace.render());}',['one'],'ONE'],
    ['namespace=>namespace.render()',all,'ONE',true],
    ['namespace=>namespace.render()',all,'ONE',true,false,'.then(ns=>ns)'],
    ['()=>"READY"',[],'READY'],
    ['function(){return "READY";}',[],'READY'],
    ['()=>{const inner=function(value){return arguments[0];};return inner("READY");}',[],'READY'],
    ['()=>"READY"',['one'],'READY',false,true],
    ['()=>"READY"',all,'READY',true],
  ];
  for (const [index,[callback,expected,expectedValue,thenable,effect,chain='',localNamespace=false]] of cases.entries()) {
    await writeFile(target,exports+(callback===classCall ? localClass : '')+(thenable ? 'import {one} from "./shared.js";export function then(resolve){resolve({render:one});}' : '')
      +(effect ? 'import {one as initialize} from "./shared.js";globalThis.__linguiniDemandEffects.push(initialize());' : ''));
    const source = localNamespace === 'module'
      ? "const mod=await import('./promise-lazy.js'); export function action(){return mod.render();}"
      : localNamespace
        ? "export async function action(){const mod=await import('./promise-lazy.js'); const render=mod.render; return render();}"
        : `export function action(){return import('./promise-lazy.js')${chain}.then(${callback});}`;
    await writeFile(entry,source);
    let plan,receipt;
    const host={
      name:'promise-demand-fixture',
      resolveId(id){if(id.startsWith('virtual:'))return '\0'+id;},
      load(id){
        if(id.startsWith('\0virtual:')) {
          const name=Buffer.from(id.split('/').at(-1),'hex').toString('utf8');
          return `export function message(){return ${JSON.stringify(name.toUpperCase())};}`;
        }
      },
    };
    const run=(prepare=true,modulePreload=false)=>build({configFile:false,root,logLevel:'silent',plugins:[{
      ...host,
      async generateBundle(){
        if (!prepare) return;
        const entries=[entry],config={root,build:{target:'es2022',minify:true,assetsDir:'assets'}};
        plan=await pageMessagePlan(this,entries,config);
        receipt=await compilePageBundles(this,[{id:'/',entries}],
          {messages,baseLocale:'en',effectiveLocales:['en']},config);
      },
    }],build:{write:false,modulePreload,
      ...(localNamespace === 'module' ? {target:'es2022'} : {}),
      rollupOptions:{input:entry,preserveEntrySignatures:'strict'}}});
    const result=await run();
    assert.deepEqual(plan.messages,[],callback);
    assert.deepEqual(plan.deferred.find(boundary=>boundary.id===target)?.messages??[],expected,callback);
    const payload=receipt.deferred[target]?.['/'].en;
    const assets=result.output.filter(item=>item.type==='asset');
    assert.equal(assets.length,expected.length?1:0,callback);
    if (expected.length) {
      assert.deepEqual(payload.messages,expected,callback);
      const source=assets.find(asset=>asset.fileName===payload.file).source;
      assert.doesNotMatch(source,/\bimport\b/);
      const module=await import('data:text/javascript;base64,'+Buffer.from(source).toString('base64'));
      assert.deepEqual(Object.keys(module.messages).sort(),expected.map(name=>String(all.indexOf(name))).sort(),callback);
      for (const name of expected) assert.equal(module.messages[all.indexOf(name)](),name.toUpperCase(),callback);
    } else assert.equal(payload,undefined,'ignored pure namespaces must not emit an empty locale asset');
    const output=path.join(root,'promise-output',String(index));
    for (const chunk of result.output.filter(item=>item.type==='chunk')) {
      const file=path.join(output,chunk.fileName);
      await mkdir(path.dirname(file),{recursive:true});
      await writeFile(file,chunk.code);
    }
    const application=await import(pathToFileURL(path.join(output,result.output.find(item=>item.type==='chunk'&&item.isEntry).fileName)).href);
    const previous=globalThis.__linguiniDemandSelected;
    const previousEffects=globalThis.__linguiniDemandEffects;
    try {
      globalThis.__linguiniDemandSelected='debug';
      globalThis.__linguiniDemandEffects=[];
      let value=await application.action();
      if (typeof value==='function') value=value();
      else if (value&&typeof value==='object'&&!Array.isArray(value)) value=[value.render(),value.default(),value.debug()];
      assert.deepEqual(value,expectedValue,callback);
      if (callback === conditional) {
        globalThis.__linguiniDemandSelected = false;
        assert.equal(await application.action(),'TWO');
      }
      if (effect) {
        assert.deepEqual(globalThis.__linguiniDemandEffects,['ONE']);
        assert.equal(await application.action(),'READY');
        assert.deepEqual(globalThis.__linguiniDemandEffects,['ONE'],'planning must preserve cached module identity and initialize only once');
      }
    } finally {
      if (previous===undefined) delete globalThis.__linguiniDemandSelected;
      else globalThis.__linguiniDemandSelected=previous;
      if (previousEffects===undefined) delete globalThis.__linguiniDemandEffects;
      else globalThis.__linguiniDemandEffects=previousEffects;
    }
    if (index===0 || expected.length===0 || effect) for (const preload of [false,true]) {
      const reference=await run(false,preload);
      const planned=preload ? await run(true,preload) : result;
      const chunks=output=>output.output.filter(item=>item.type==='chunk').map(item=>[item.fileName,item.code]).sort();
      assert.deepEqual(chunks(planned),chunks(reference),'analysis must preserve the application preload program byte-for-byte');
    }
  }
  await writeFile(entry,"export function action(){return import('./promise-lazy.js').then(function(namespace){return arguments[0].render();});}");
  await writeFile(target,exports);
  const checkPlan = () => build({configFile:false,root,logLevel:'silent',plugins:[{
    name:'unsupported-namespace-use',
    resolveId(id){if(id.startsWith('virtual:'))return '\0'+id;},
    load(id){if(id.startsWith('\0virtual:'))return 'export function message(){return globalThis.message();}';},
    async generateBundle(){await pageMessagePlan(this,[entry],{root,build:{target:'es2022'}});},
  }],build:{write:false,rollupOptions:{input:entry,preserveEntrySignatures:'strict'}}});
  await assert.rejects(checkPlan(), /cannot determine deferred import exports accessed through callback arguments/);
  await writeFile(target,exports+'export function renderViaReceiver(){return this.debug();}');
  for (const source of [
    "export function action(){return import('./promise-lazy.js').then(ns=>ns.renderViaReceiver());}",
    "export function action(){return import('./promise-lazy.js').then(ns=>{const copy=ns;return copy.renderViaReceiver()});}",
    "export async function action(){return (await import('./promise-lazy.js')).renderViaReceiver();}",
    "export function action(){return import('./promise-lazy.js').then(ns=>ns[globalThis.choice?'render':'renderViaReceiver']());}",
  ]) {
    await writeFile(entry,source);
    await assert.rejects(checkPlan(), /deferred export "renderViaReceiver".*module namespace receiver/, source);
  }
  await writeFile(entry,"export function action(){return import('./promise-lazy.js').then(ns=>ns.renderViaReceiver());}");
  for (const local of [
    'class Local extends this.Base {}',
    'class Local { [this.key] = 1; }',
    'class Local { [this.key]() {} }',
  ]) {
    await writeFile(target,exports+`export function renderViaReceiver(){ ${local} return new Local(); }`);
    await assert.rejects(checkPlan(), /deferred export "renderViaReceiver".*module namespace receiver/, local);
  }
}


async function verifyPreparedVariants(root,{build,pageMessagePlan,compilePageBundles}) {
  const virtual=name=>'virtual:linguini/message/'+Buffer.from(name).toString('hex');
  const messages=new Map();
  for (const name of ['a','b','c','initial','unused']) {
    const locales=new Map();
    for (const locale of ['en','fr']) {
      if (name==='b'&&locale==='fr') continue;
      const file=path.join(root,`${name}-${locale}.js`);
      await writeFile(file,`export const message=()=>${JSON.stringify(name==='unused'?'FORBIDDEN_VARIANT':name+':'+locale)};`);
      locales.set(locale,{module:file});
    }
    messages.set(name,{locales});
  }
  const manifest={messages,baseLocale:'en',effectiveLocales:['en','fr']};
  const ids=new Map([...messages.keys()].sort().map((name,index)=>[name,String(index)]));
  for (const extra of [false,true]) for (const coverage of ['parent','partial','direct','cycle']) {
    const entry=path.join(root,'entry.js');
    const parent=path.join(root,'parent.js');
    const child=path.join(root,'child.js');
    const files={
      'entry.js':`export {message as initial} from ${JSON.stringify(virtual('initial'))};
        export async function parent(){const {render,one,two}=await import('./parent.js');return {render,one,two};}
        ${coverage==='direct'?"export async function direct(){const {two}=await import('./child.js');return two();}":''}`,
      'parent.js':`import {message as a} from ${JSON.stringify(virtual('a'))};
        ${coverage!=='partial'?'import {message as b} from '+JSON.stringify(virtual('b'))+';':''}
        export const render=()=>a()${coverage!=='partial'?'+b()':''};
        export async function one(){const {one${coverage==='cycle'?',cycle':''}}=await import('./child.js');return ${coverage==='cycle'?'[one(),cycle]':'one()'};}
        export async function two(){const {two}=await import('./child.js');return two();}`,
      'child.js':`import {message as a} from ${JSON.stringify(virtual('a'))};
        import {message as b} from ${JSON.stringify(virtual('b'))};
        ${extra?'import {message as c} from '+JSON.stringify(virtual('c'))+';':''}
        export const one=()=>a()${extra?'+c()':''}; export const two=()=>b()${extra?'+c()':''};
        export {message as debug} from ${JSON.stringify(virtual('unused'))};
        ${coverage==='cycle'?"export async function cycle(){const {one}=await import('./parent.js');return one();}":''}`,
    };
    for (const [name,source] of Object.entries(files)) await writeFile(path.join(root,name),source);
    let receipt,plan;
    const run=(deferredVariants=false)=>build({
      configFile:false,root,logLevel:'silent',
      plugins:[{
        name:'prepared-variant-fixture',
        resolveId(id){if(id.startsWith('virtual:'))return '\0'+id;},
        load(id){if(id.startsWith('\0virtual:'))return 'export function message(){return globalThis.unknown();}';},
        async generateBundle(){
          const entries=[entry];
          plan=await pageMessagePlan(this,entries,{root,deferredVariants,build:{target:'es2022'}});
          receipt=await compilePageBundles(this,[{id:'/',entries}],manifest,
            {root,deferredVariants,build:{target:'es2022',minify:true,assetsDir:'assets'}});
        },
      }],
      build:{write:false,rollupOptions:{input:entry,preserveEntrySignatures:'strict'}},
    });
    if (coverage!=='parent') {
      await assert.rejects(run,/require different message sets; adapter must enable call-site preparation/);
      if(coverage==='direct' && extra) await assert.rejects(run(true),/parent paths supply different messages needed by a deferred call/);
      if(coverage==='direct' && !extra) {
        const result=await run(true);
        const choices=receipt.deferredVariants[child]['/'];
        assert.deepEqual(Object.keys(choices.find(item=>item.exports[0]==='one').payloads),[]);
        for(const locale of ['en','fr']) {
          assert.deepEqual(receipt.deferred[parent]['/'][locale].messages,['a','b']);
          assert.deepEqual(choices.find(item=>item.exports[0]==='two').payloads[locale].messages,['b']);
        }
        assert.equal(result.output.filter(item=>item.type==='asset').length,6);
      }
      if(coverage!=='cycle') continue;
    }
    const result=await run(coverage==='cycle');
    const planned=plan.deferred.find(boundary=>boundary.id===child);
    assert.deepEqual(planned.available,['a','b','initial']);
    assert.deepEqual(planned.messages,extra?['a','b','c']:['a','b']);
    assert.deepEqual(plan.messages,['initial']);
    const assets=new Map(result.output.filter(item=>item.type==='asset').map(item=>[item.fileName,item.source]));
    assert.equal(assets.size,extra?6:4,'one asset per actual initial/parent/additional closure and locale');
    if (!extra) assert.equal(receipt.deferred[child],undefined,'already prepared variants emit no extra payload');
    for (const locale of ['en','fr']) {
      const variants=receipt.deferredVariants?.[parent]?.['/'];
      if(coverage==='cycle') {
        assert.equal(variants.length,2);
        assert.deepEqual(Object.keys(variants.find(item=>item.exports.length===1).payloads),[],
          'returning to the parent via one needs no additional messages');
      }
      const initialParent=variants?.find(item=>item.exports.includes('render')).payloads ?? receipt.deferred[parent]['/'];
      const payloads=[receipt.pages['/'][locale],initialParent[locale]];
      assert.deepEqual(payloads.map(payload=>payload.messages),[['initial'],['a','b']]);
      if (extra) {
        const additional=receipt.deferred[child]['/'][locale];
        assert.deepEqual(additional.messages,['c'],'both export variants share only their unprepared demand');
        payloads.push(additional);
      }
      for (const payload of payloads) {
        const code=assets.get(payload.file);
        assert.doesNotMatch(code,/FORBIDDEN_VARIANT|\bimport\b/);
        const module=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
        assert.deepEqual(Object.keys(module.messages).sort(),payload.messages.map(name=>ids.get(name)).sort());
        for (const name of payload.messages) assert.equal(module.messages[ids.get(name)](),name+':'+(name==='b'?'en':locale));
      }
    }
  }
}
