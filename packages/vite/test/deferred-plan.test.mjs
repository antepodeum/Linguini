import assert from 'node:assert/strict';
import test from 'node:test';
import {planDeferredVariants,withPreparedMessages} from '../src/deferred-plan.js';

test('prepared message facts intersect all parent paths and remain sound through cycles and empty transit modules', () => {
  const boundary = (id,messages,deferred=[]) => ({id,messages,deferred});
  const cases = [
    {roots:['a'],nodes:[boundary('c',['last','shared']),boundary('b',[],['c']),boundary('a',['shared'],['b'])],
      expected:{a:['initial'],b:['initial','shared'],c:['initial','shared']}},
    {roots:['a','b'],nodes:[boundary('a',['one','shared'],['c']),boundary('b',['two','shared'],['c']),boundary('c',['last','one','two','shared'])],
      expected:{a:['initial'],b:['initial'],c:['initial','shared']}},
    {roots:['a','c'],nodes:[boundary('a',['shared'],['c']),boundary('c',['last','shared'])],
      expected:{a:['initial'],c:['initial']}},
    {roots:['a'],nodes:[boundary('b',['two'],['a']),boundary('a',['one'],['b'])],
      expected:{a:['initial'],b:['initial','one']}},
    {roots:['a','b'],nodes:[boundary('b',['two'],['a']),boundary('a',['one'],['b'])],
      expected:{a:['initial'],b:['initial']}},
  ];
  for (const {roots,nodes,expected} of cases) {
    const original = structuredClone(nodes);
    const plan = withPreparedMessages({messages:['initial'],deferred:roots},nodes);
    assert.deepEqual(Object.fromEntries(plan.map(item => [item.id,item.available])),expected);
    assert.deepEqual(nodes,original,'planning must not mutate demand records');
  }
  const cycle = [boundary('a',['one','extra'],['b']),boundary('b',['one','two'],['a'])];
  for (const [roots,partial] of [[['a'],false],[['a','b'],true]]) {
    const [first] = withPreparedMessages({messages:[],deferred:roots},cycle);
    assert.deepEqual(first.additional,['one','extra'],'the cycle cannot supply its own first read');
    assert.deepEqual(first.partialParents,partial?[['one','two']]:[],'only an independent path through b can supply one first');
  }
  const [covered]=withPreparedMessages({messages:[],deferred:['a','b']},[
    boundary('a',['one'],['b']),boundary('b',['one','two'],['a']),
  ]);
  assert.deepEqual(covered.additional,['one'],'the independent direct import still needs one');
  assert.deepEqual(covered.partialParents,[],'the other entry supplies a complete covering payload');
  for (const [messages,partial] of [[['one','two','three'],false],[['one'],true]]) {
    const [leaf]=withPreparedMessages({messages:[],deferred:['leaf','parent']},[
      boundary('leaf',['one','two']),boundary('transit',[],['leaf']),boundary('parent',messages,['transit']),
    ]);
    assert.deepEqual(leaf.partialParents,partial?[messages]:[],'a transit module must preserve the actual supplying payload');
  }
  assert.throws(() => withPreparedMessages({messages:[],deferred:[]},[
    boundary('a',['one'],['b']),boundary('b',['two'],['a']),
  ]),/cannot determine the parent paths/);
});

test('partial suppliers narrow a child across a chain, without combining independent branches', () => {
  const initial={messages:[],deferred:['parent','child']};
  const child={id:'child',messages:['a','b','c','d'],deferred:[]};
  const earlier={id:'parent',messages:['a'],deferred:['transit']};
  const transit={id:'transit',messages:[],deferred:['middle']};
  const middle={id:'middle',messages:['b'],deferred:['last']};
  const last={id:'last',messages:['c'],deferred:['child']};
  const [chained]=withPreparedMessages(initial,[child,earlier,transit,middle,last],true);
  assert.deepEqual(chained.remainders.filter(edge=>edge.full!==chained.additional),[
    {full:['a','b','d'],parent:['b'],remaining:['a','d']},
    {full:['a','d'],parent:['a'],remaining:['d']},
  ]);
  const [separate]=withPreparedMessages({...initial,deferred:['parent','middle','last','child']},
    [child,...[earlier,middle,last].map(item=>({...item,deferred:['child']}))],true);
  assert.equal(separate.remainders.length,3);
  assert.ok(separate.remainders.every(edge=>edge.remaining.length===3));
});

test('lazy exports sharing one initializer reuse one difference per distinct selection', () => {
  const variants = ['a','b','c','a'].map((name,index) => ({
    exports:['action'+index],messages:[name,'shared'],calls:[],
  }));
  variants.push({exports:['unrelated'],messages:['x','y'],calls:[]},
    {exports:['subset'],messages:['shared'],calls:[]});
  const plan = deferredRemainders => planDeferredVariants(
    {messages:[],calls:variants.map(({exports}) => ({id:'lazy',exports}))},
    [{id:'lazy'}],new Map([['lazy',variants]]),{deferredVariants:true,deferredRemainders},
  )[0];
  assert.equal(plan(false).remainders,undefined);
  const {remainders,messageVariants} = plan(true);
  assert.deepEqual(messageVariants.map(item=>item.additional),variants.map(item=>item.messages));
  assert.deepEqual(remainders.map(item=>item.remaining.join()).sort(),['a','b','c']);
  for (const {full,parent,remaining} of remainders) {
    assert.deepEqual(full,[...remaining,'shared']);
    assert.deepEqual(full.filter(name=>parent.includes(name)),['shared']);
  }
});
