import assert from 'node:assert/strict';
import test from 'node:test';
import {createWebRouting, createWebLocaleI18n, createWebI18n, createLocaleRequestContext, pathLocale, cookieLocale, requestLanguage, localStorageLocale, serializeLocaleCookie, alternateLinks, shouldLocalizeHref, shouldLocalizeLink, localizeHrefAttribute, localizeLinkHref} from '../dist/index.js';
import {createLocaleSwitchHandler, persistLocaleCookie} from '../dist/server.js';

const runtime = {locales:['en','fr','ar'],baseLocale:'en',getTextDirection:locale => locale === 'ar' ? 'rtl' : 'ltr'};
const environment = {base:'/app',origin:'https://example.test'};

test('known-locale routing shares URL policy without request selection or redirects', () => {
  const policy={routing:{localePrefix:'always'},routes:{exclude:['/private/**']},
    locale:{switch:{writesCookie:true,writesPath:true,writesLocalStorage:false}}};
  const routes=createWebRouting(runtime,policy,environment);
  const full=createWebLocaleI18n(runtime,policy,environment);
  assert.deepEqual(routes.options,full.options);
  for(const key of ['resolveLocale','resolveLocaleSync','getCanonicalRedirect']) assert.equal(key in routes,false);
  for(const locale of runtime.locales) {
    assert.deepEqual(routes.htmlAttrs(locale),full.htmlAttrs(locale));
    for(const path of ['/app/fr/cart?q=1#detail','/private/one','https://external.test/account']) {
      assert.equal(routes.localizeHref(path,locale),full.localizeHref(path,locale));
      assert.equal(routes.delocalizePathname(path),full.delocalizePathname(path));
      assert.equal(routes.shouldExclude(path),full.shouldExclude(path));
    }
  }
  assert.throws(()=>createWebRouting(runtime,{locale:{sources:[pathLocale()]}}),/createWebLocaleI18n/);
  assert.throws(()=>createWebRouting(runtime,{cookie:{name:'bad name'}}),/cookie name/);
  let reads=0;
  const web=createWebLocaleI18n(runtime,{locale:{get sources(){reads++;return [pathLocale()];}}},environment);
  assert.equal(web.resolveLocaleSync({url:'/app/fr/cart'}),'fr');
  assert.equal(reads,1,'validate and use the same resolver list');
});

test('application origins validate at construction without changing per-request URL handling', () => {
  for (const origin of [undefined,'https://example.test','http://localhost:8080','https://example.test/base/',new URL('https://[::1]:443')]) {
    const web=createWebLocaleI18n(runtime,{}, {origin});
    assert.equal(web.options.environment.origin,origin);
  }
  let originReads=0;
  const web=createWebLocaleI18n(runtime,{}, {get origin(){originReads++;return environment.origin;}});
  assert.equal(originReads,1,'capture configured origins once');
  const base=createWebLocaleI18n(runtime,{}, {origin:'https://example.test/base/'});
  assert.equal(base.localizeUrl('page','fr').href,'https://example.test/fr/base/page');
  assert.equal(shouldLocalizeHref(web, '/page',{origin:'http://['}),false);
  assert.throws(()=>web.localizeUrl('/page','fr',{origin:'http://['}),/Linguini: invalid URL/);
  for (const origin of ['', 'relative.example', '/app', '//example.test', 'http://[', 'ftp://example.test', 'file:///tmp/app', 'data:text/plain,locale', 'javascript:alert(1)', 'https://user@example.test', 'https://user:password@example.test', new URL('ftp://example.test'), null, 42]) {
    for (const create of [createWebLocaleI18n,createWebI18n]) {
      assert.throws(()=>create(runtime,{}, {origin}),{name:'TypeError',message:'Invalid web environment origin'});
    }
  }
});

test('runtime sources are explicit, ordered capabilities independent of message generation', () => {
  const input = {url:'https://example.test/app/fr/shop',cookie:'LOCALE=ar',headers:new Headers({'accept-language':'en'})};
  assert.equal(createWebLocaleI18n(runtime, {}, environment).resolveLocaleSync(input), 'en');
  const web = createWebLocaleI18n(runtime, {locale:{sources:[pathLocale(),cookieLocale({name:'LOCALE'}),requestLanguage()]}}, environment);
  assert.equal(web.resolveLocaleSync(input), 'fr');
  assert.equal(web.resolveLocaleSync({...input,url:undefined}), 'ar');
  assert.equal(web.resolveLocaleSync({headers:new Headers({'accept-language':'fr;q=0.8,en;q=0.2'})}), 'fr');
  assert.equal(web.localizeHref('/app/en/shop?q=1#part','fr'), '/app/fr/shop?q=1#part');
  assert.equal(web.localizeHref('https://external.test/shop','fr'), 'https://external.test/shop');
  assert.equal(localizeHrefAttribute(web, 'javascript:alert(1)','fr'), 'javascript:alert(1)');
  assert.equal(web.shouldExclude('http://['), false);
  assert.equal(web.htmlAttrs('ar').dir, 'rtl');
  const globalCookie=createWebLocaleI18n(runtime,{cookie:{name:'GLOBAL',httpOnly:true},locale:{sources:[cookieLocale({secure:true})]}});
  assert.equal(globalCookie.resolveLocaleSync({cookie:'GLOBAL=fr'}),'fr');
  assert.match(serializeLocaleCookie(globalCookie,'fr'),/HttpOnly/);
  assert.match(serializeLocaleCookie(globalCookie,'fr'),/Secure/);
  assert.throws(() => createWebLocaleI18n(runtime,{locale:{sources:['path']}}), /capabilities/);
  assert.throws(() => createWebLocaleI18n(runtime,{locale:{sources:[pathLocale(),pathLocale()]}}), /Duplicate/);
  assert.throws(() => createWebLocaleI18n(runtime,{locale:{sources:[cookieLocale({name:'bad;name'})]}}), /cookie name/);
  assert.throws(() => createWebLocaleI18n(runtime,{locale:{sources:[cookieLocale({sameSite:'none'})]}}), /secure/);
  assert.equal(createWebLocaleI18n(runtime,{locale:{sources:[localStorageLocale()]}}).resolveLocaleSync({localStorage:{getItem(){throw Error('denied');}}}), 'en');
});

test('JavaScript policies reject malformed switches, storage keys and exclusions at setup', () => {
  const plan = {writesCookie: true, writesLocalStorage: false, writesPath: false};
  for (const create of [createWebRouting, createWebLocaleI18n]) {
    for (const value of [null, {}, ...Object.keys(plan).map(key => ({...plan, [key]: 'false'}))]) {
      assert.throws(() => create(runtime, {locale: {switch: value}}), /switch plan/);
    }
    for (const key of [42, {}, '', 'line\nbreak']) {
      assert.throws(() => create(runtime, {localStorage: {key}}), /storage key/);
    }
    for (const exclude of ['/api', [null], [false], [{}], ['api'], ['//api'], ['/api?x']]) {
      assert.throws(() => create(runtime, {routes: {exclude}}), /Route exclusions/);
    }
  }
});

test('path resolution and link generation share a normalized mount point', () => {
  for (const base of ['app', '/app', '/app/', '//app///']) {
    const web = createWebLocaleI18n(runtime, {locale:{sources:[pathLocale()]}}, {...environment,base});
    assert.equal(web.options.environment.base, '/app');
    assert.equal(web.options.cookie.path, '/app');
    assert.equal(web.resolveLocaleSync({url:'/app//FR/cart/fr?x=ar'}), 'fr');
    assert.equal(web.resolveLocaleSync({url:'/application/fr'}), 'en');
    assert.equal(web.resolveLocaleSync({url:'/app/%66r/cart'}), 'en');
    assert.equal(web.localizeHref('/app/fr/cart?q=1#item', 'fr'), '/app/fr/cart?q=1#item');
    assert.equal(web.delocalizePathname('/app/fr/cart'), '/app/cart');
    assert.equal(web.getCanonicalRedirect('/app/fr/cart','fr'), undefined);
  }
  for (const base of ['', '/', '///']) {
    const web = createWebLocaleI18n(runtime, {locale:{sources:[pathLocale()]}}, {...environment,base});
    assert.equal(web.options.environment.base, '');
    assert.equal(web.options.cookie.path, '/');
    assert.equal(web.resolveLocaleSync({url:'/Fr/cart'}), 'fr');
    assert.equal(web.localizeHref('/fr/cart', 'fr'), '/fr/cart');
  }
});

test('locale paths preserve the input trailing slash across prefixes and mounts', () => {
  for (const base of ['', '/app']) {
    for (const localePrefix of ['always', 'except-default', 'never']) {
      const web = createWebLocaleI18n(runtime, {routing:{localePrefix}}, {...environment,base});
      for (const suffix of ['', '/']) {
        const path = `${base}/shop${suffix}`;
        const french = localePrefix === 'never' ? path : `${base}/fr/shop${suffix}`;
        const english = localePrefix === 'always' ? `${base}/en/shop${suffix}` : path;
        assert.equal(web.localizeHref(path + '?q=1#item','fr'), french + '?q=1#item');
        assert.equal(web.localizeUrl(french,'en').pathname, english);
        assert.equal(web.delocalizePathname(french), path);
        assert.equal(web.getCanonicalRedirect(french,'fr'), undefined);
        assert.equal(web.getCanonicalRedirect(path,'fr'), french === path ? undefined : french);
      }
      const root = localePrefix === 'never' ? base + '/' : base + '/fr/';
      assert.equal(web.localizeHref('/','fr'), root);
      assert.equal(web.delocalizePathname(root), base + '/');
      if (base) assert.equal(web.localizeHref(base,'fr'), root.slice(0,-1));
    }
  }
});

test('locale metadata never enumerates or forwards message-runtime capabilities', () => {
  const full = {...runtime};
  for (const key of ['messages', 'l', 'createLinguini', 'prepareLinguini']) {
    Object.defineProperty(full, key, {enumerable:true,get() {throw Error(`metadata read catalog ${key}`);}});
  }
  Object.defineProperty(full, Symbol('catalog'), {enumerable:true,get() {throw Error('metadata read symbol catalog');}});
  const metadata = new Proxy(full, {ownKeys() {throw Error('metadata enumerated full runtime');}});
  const web = createWebLocaleI18n(metadata, {locale:{sources:[pathLocale()]}}, environment);
  assert.equal(web.resolveLocaleSync({url:'https://example.test/app/fr/shop'}), 'fr');
  assert.deepEqual(web.htmlAttrs('ar'), {lang:'ar',dir:'rtl'});
  const context = createLocaleRequestContext(web, 'fr');
  assert.equal(context.localizeHref('/app/en/cart'), '/app/fr/cart');
  for (const key of ['messages', 'l', 'createLinguini', 'prepareLinguini']) assert.equal(Object.hasOwn(web,key),false);
  assert.equal(Object.getOwnPropertySymbols(web).length,0);
  assert.equal('serializeLocaleCookie' in web,false);
  assert.equal('setLocaleCookie' in web,false);
});

test('explicit cookie transports preserve serialization, append headers, and prefer cookie sinks', () => {
  const web = createWebLocaleI18n(runtime, {cookie:{name:'LANG',path:'/app',domain:'example.test',sameSite:'strict',httpOnly:true}}, environment);
  const input={origin:'https://example.test',maxAge:60};
  const serialized=serializeLocaleCookie(web,'fr',input);
  assert.equal(serialized,'LANG=fr; Max-Age=60; Path=/app; Domain=example.test; SameSite=strict; Secure; HttpOnly');
  const response=new Response('stream',{headers:{'set-cookie':'theme=dark; Path=/'}});
  persistLocaleCookie(web,response,'fr',input);
  assert.deepEqual(response.headers.getSetCookie(),['theme=dark; Path=/',serialized]);
  const calls=[];
  persistLocaleCookie(web,{cookies:{set(...args){calls.push(args);}},headers:{append(){assert.fail('cookie sink must take precedence');}}},'fr',input);
  assert.deepEqual(calls,[['LANG','fr',{path:'/app',domain:'example.test',maxAge:60,sameSite:'strict',secure:true,httpOnly:true}]]);
  assert.equal(serializeLocaleCookie(web,'fr',{...input,secure:false,httpOnly:false}), 'LANG=fr; Max-Age=60; Path=/app; Domain=example.test; SameSite=strict');
});

test('effective cookie policy is checked before either transport writes', () => {
  for (const create of [createWebRouting, createWebLocaleI18n]) {
    assert.throws(() => create(runtime, {}, {base:'/app; Domain=example.test'}), /cookie path/);
    for (const domain of ['bad..test', '-bad.test', 'bad-.test', 'a'.repeat(64)]) {
      assert.throws(() => create(runtime, {cookie:{domain}}), /cookie domain/);
    }
  }
  const web = createWebLocaleI18n(runtime, {cookie:{sameSite:'none', secure:true}}, environment);
  const response = new Response(null, {headers:{'set-cookie':'session=existing'}});
  const calls = [];
  const sink = {cookies:{set(...args) { calls.push(args); }}};
  for (const invalid of [
    {secure:false}, {secure:'true'}, {httpOnly:'false'}, {maxAge:'5; Path=/other'},
    {maxAge:0}, {maxAge:-1}, {maxAge:1.5}, {maxAge:NaN}, {maxAge:2**53},
  ]) {
    assert.throws(() => serializeLocaleCookie(web, 'fr', invalid), TypeError);
    assert.throws(() => persistLocaleCookie(web, response, 'fr', invalid), TypeError);
    assert.throws(() => persistLocaleCookie(web, sink, 'fr', invalid), TypeError);
  }
  assert.deepEqual(calls, []);
  assert.deepEqual(response.headers.getSetCookie(), ['session=existing']);
  assert.match(serializeLocaleCookie(web, 'fr', {maxAge:10}), /Max-Age=10; Path=\/app; SameSite=none; Secure$/);
});

test('cookie persistence evaluates only the selected sink and policy values', () => {
  const web = createWebLocaleI18n(runtime, {cookie:{name:'LANG'}});
  Object.defineProperty(web.options.environment,'origin',{get(){assert.fail('explicit secure override must suffice');}});
  const calls = [];
  function once(name,value) {
    return function() {
      assert.ok(!calls.includes(name), `repeated access to ${name}`);
      calls.push(name);
      return value;
    };
  }
  const cookies = Object.defineProperty({},'set',{get:once('set',function(name,value,attrs) {
    assert.equal(this,cookies);
    assert.deepEqual([name,value,attrs.secure,attrs.maxAge],['LANG','fr',false,37]);
  })});
  const sink = Object.defineProperty({get headers(){assert.fail('unused headers');}},'cookies',{get:once('cookies',cookies)});
  const input = Object.defineProperties({},{
    secure:{get:once('secure',false)},maxAge:{get:once('maxAge',37)},
  });
  persistLocaleCookie(web,sink,'fr',input);
  assert.deepEqual(calls,['cookies','set','maxAge','secure']);
  persistLocaleCookie(web,{},'fr',{get secure(){assert.fail('unused transport');}});
  const response = new Response();
  persistLocaleCookie(web,response,'fr',{get secure(){return true;}});
  assert.match(response.headers.get('set-cookie'),/; Secure/);
});

test('automatic secure cookies use request, configured, and browser origins in order', context => {
  const descriptor=Object.getOwnPropertyDescriptor(globalThis,'location');
  context.after(()=>{if(descriptor) Object.defineProperty(globalThis,'location',descriptor);else delete globalThis.location;});
  Object.defineProperty(globalThis,'location',{configurable:true,value:{href:'https://browser.test/page'}});
  for (const [origin,policy,input,expected] of [
    ['https://configured.test','auto',{},true],
    [new URL('https://configured.test'),'auto',{},true],
    ['http://configured.test','auto',{},false],
    [undefined,'auto',{},true],
    ['https://configured.test','auto',{origin:'http://request.test'},false],
    ['http://configured.test','auto',{origin:new URL('https://request.test')},true],
    ['https://configured.test','auto',{origin:'http://['},false],
    ['https://configured.test','auto',{secure:false},false],
    ['http://configured.test','auto',{secure:true},true],
    ['https://configured.test',false,{},false],
    ['http://configured.test',true,{},true],
    ['https://configured.test',true,{secure:false},false],
    ['http://configured.test',false,{secure:true},true],
  ]) {
    const web=createWebLocaleI18n(runtime,{cookie:{secure:policy}},{origin});
    assert.equal(/; Secure(?:;|$)/.test(serializeLocaleCookie(web,'fr',input)),expected,`${origin}; ${JSON.stringify(input)}`);
    let actual;
    persistLocaleCookie(web,{cookies:{set(_name,_value,options){actual=options.secure;}}},'fr',input);
    assert.equal(actual,expected,'cookie and header transports must agree');
  }
  Object.defineProperty(globalThis,'location',{configurable:true,value:{href:'http://browser.test/page'}});
  const web=createWebLocaleI18n(runtime);
  assert.doesNotMatch(serializeLocaleCookie(web,'fr'),/; Secure(?:;|$)/);
  const configured=createWebLocaleI18n(runtime,{}, {origin:'https://configured.test'});
  assert.match(serializeLocaleCookie(configured,'fr'),/; Secure(?:;|$)/);
  delete globalThis.location;
  assert.doesNotMatch(serializeLocaleCookie(web,'fr'),/; Secure(?:;|$)/);
  assert.match(serializeLocaleCookie(configured,'fr'),/; Secure(?:;|$)/);
});

test('cookie and switch endpoint policy runs at application startup and rejects unsafe returns', () => {
  const web = createWebLocaleI18n(runtime, {routing:{localePrefix:'never'},locale:{sources:[cookieLocale({name:'LANG',httpOnly:true,secure:true})]}}, environment);
  const handle = createLocaleSwitchHandler(web,{path:'/locale/{locale}/set',returnQuery:'next',status:307});
  for (const target of ['//external.test','%2F%2Fexternal.test','https://external.test/path','%5C%5Cexternal.test']) {
    const url = new URL('/app/locale/fr/set?next='+encodeURIComponent(target), environment.origin);
    const response = handle({url,request:new Request(url)});
    assert.equal(response.headers.get('location'), '/app');
    assert.match(response.headers.get('set-cookie'), /^LANG=fr;/);
    assert.match(response.headers.get('set-cookie'), /HttpOnly/);
    assert.equal(response.status,307);
  }
  const url = new URL('/app/locale/ar/set?next='+encodeURIComponent('/app/shop?q=1#part'), environment.origin);
  assert.equal(handle({url,request:new Request(url)}).headers.get('location'), '/app/shop?q=1#part');
  for (const path of ['/app/locale/no/set','/app/locale/fr/wrong','/app/locale/%ZZ/set','/app/locale/fr/extra/set']) {
    const url = new URL(path,environment.origin);
    assert.equal(handle({url,request:new Request(url)}), undefined);
  }
  assert.throws(() => createLocaleSwitchHandler(web,{path:'/missing-marker'}), /Invalid/);
});

test('message-enabled request contexts preload before calls and isolate concurrent request input', async () => {
  const prepared = new Set();
  const web = createWebI18n({...runtime,
    async prepareLinguini(locale) {await new Promise(resolve => setTimeout(resolve,locale==='fr'?5:1));prepared.add(locale);},
    createLinguini(locale) {assert.ok(prepared.has(locale));return {greeting:name => `${locale}:${name}`};},
  },{locale:{sources:[pathLocale()]}},environment);
  const [fr,en] = await Promise.all(['fr','en'].map(locale => web.resolveRequest(new Request(`https://${locale}.test/app/${locale}/page`))));
  assert.equal(fr.messages.greeting('Ada'),'fr:Ada');
  assert.equal(en.messages.greeting('Ada'),'en:Ada');
  assert.equal(fr.localizeUrl('/next').origin,'https://fr.test');
  assert.equal(en.localizeUrl('/next').origin,'https://en.test');
});

test('request resolution reads each header bag once and honors authoritative framework cookies', async () => {
  const web=createWebI18n({...runtime,createLinguini:locale=>({locale})},
    {locale:{sources:[cookieLocale({name:'LANG'}),requestLanguage()]}},environment);
  async function resolve({override=false,same=false,raw,provided,explicit,framework,throws=false}) {
    const reads=[];
    let headersRead=0;
    function headers(label,cookie) {
      return {get(name) {
        assert.equal(this,label==='request'?original:alternate,'header methods retain their receiver');
        reads.push(label+':'+name);
        if(name==='cookie') {
          if(throws&&label==='override') throw Error('unavailable override');
          return cookie??null;
        }
        return name==='accept-language'?'fr':null;
      }};
    }
    const original=headers('request',raw);
    const alternate=same?original:headers('override',provided);
    const request={url:'https://example.test/app/page',get headers(){headersRead++;return original;}};
    const input=Object.freeze({...(override?{headers:alternate}:{}),
      ...(explicit!==undefined?{cookie:explicit}:{}),...(framework?{getCookie:framework}:{}),marker:42});
    const context=await web.resolveRequest(request,input);
    assert.equal(context.messages.locale,context.locale);
    assert.equal(input.cookie,explicit,'resolution does not mutate the caller input');
    return {locale:context.locale,reads,headersRead};
  }
  assert.deepEqual(await resolve({framework:()=> 'ar',raw:'LANG=en'}),
    {locale:'ar',reads:[],headersRead:1},'framework cookies must bypass raw Cookie reads');
  assert.deepEqual(await resolve({framework:()=>undefined,raw:'LANG=ar'}),
    {locale:'fr',reads:['request:accept-language'],headersRead:1},'an absent framework cookie must not resurrect stale raw data');
  assert.deepEqual(await resolve({}),
    {locale:'fr',reads:['request:cookie','request:accept-language'],headersRead:1});
  assert.deepEqual(await resolve({raw:'LANG=ar'}),
    {locale:'ar',reads:['request:cookie'],headersRead:1});
  assert.deepEqual(await resolve({override:true,same:true}),
    {locale:'fr',reads:['request:cookie','request:accept-language'],headersRead:1});
  assert.deepEqual(await resolve({override:true,provided:'LANG=ar',raw:'LANG=en'}),
    {locale:'ar',reads:['override:cookie'],headersRead:0});
  assert.deepEqual(await resolve({override:true,raw:'LANG=ar'}),
    {locale:'ar',reads:['override:cookie','request:cookie'],headersRead:1});
  assert.deepEqual(await resolve({override:true,throws:true,raw:'LANG=ar'}),
    {locale:'ar',reads:['override:cookie','request:cookie'],headersRead:1});
  assert.deepEqual(await resolve({override:true,explicit:''}),
    {locale:'fr',reads:['override:accept-language'],headersRead:0},'an explicit empty cookie header remains authoritative');
});

test('transformed links use explicit link and URL policy', () => {
  const web = createWebLocaleI18n(runtime, {
    routing: {localePrefix: 'always'},
    links: {mode: 'transform'},
  }, environment);
  for (const [href, attributes, expected] of [
    ['/app/shop', {}, '/app/fr/shop'],
    ['/app/shop', {ignored: true}, '/app/shop'],
    ['/app/download', {download: true}, '/app/download'],
    ['/app/external', {rel: 'external'}, '/app/external'],
    ['https://other.example/app/shop', {}, 'https://other.example/app/shop'],
  ]) assert.equal(localizeLinkHref(web, href, 'fr', attributes), expected);
});

test('combined link localization parses one environment snapshot and isolates exclusion mutations', context => {
  const web = createWebLocaleI18n(runtime, {}, environment);
  const NativeURL = globalThis.URL;
  let parses = 0;
  globalThis.URL = class extends NativeURL {
    constructor(...args) { super(...args); parses++; }
  };
  context.after(() => { globalThis.URL = NativeURL; });
  let originReads = 0;
  let currentReads = 0;
  const input = {
    get origin() { originReads++; return environment.origin; },
    get currentUrl() { currentReads++; return environment.origin + '/app/en/shop'; },
  };
  assert.equal(localizeLinkHref(web, '/app/en/cart?q=1#part', 'fr', {}, input), '/app/fr/cart?q=1#part');
  assert.equal(parses, 3, 'resolve origin/current URL once, then parse the href once');
  assert.equal(originReads, 1);
  assert.equal(currentReads, 1);
  for (const attributes of [{download:true}, {ignored:true}, {rel:'nofollow EXTERNAL'}]) {
    assert.equal(localizeLinkHref(web, '/cart', 'fr', attributes, input), '/cart');
  }
  assert.equal(parses, 3, 'ignored link attributes must short-circuit URL parsing');
  for (const href of ['#part', '//external.test/path', 'mailto:a@example.test', 'http://[', 'https://external.test/cart']) {
    assert.equal(localizeLinkHref(web, href, 'fr', {}, input), href);
  }
  const observations = [];
  const changing = createWebLocaleI18n(runtime, {routes:{exclude:[
    url => { observations.push(url.pathname); url.pathname = '/mutated'; return false; },
    url => { observations.push(url.pathname); return false; },
  ]}}, environment);
  assert.equal(localizeLinkHref(changing, '/app/en/cart', 'fr'), '/app/fr/cart');
  assert.deepEqual(observations, ['/app/en/cart', '/mutated']);
  const failure = new Error('predicate failed');
  const throwing = createWebLocaleI18n(runtime, {routes:{exclude:[() => {throw failure;}]}}, environment);
  assert.throws(() => localizeLinkHref(throwing, '/cart', 'fr'), error => error === failure);
  const manual = createWebLocaleI18n(runtime, {links:{mode:'manual'}}, environment);
  assert.equal(localizeLinkHref(manual, '/cart', 'fr'), '/cart');
});

test('canonical redirects resolve the request URL once and isolate route predicates', () => {
  const seen = [];
  const web = createWebLocaleI18n(runtime, {routing:{canonical:'redirect'}, routes:{exclude:[
    url => { seen.push(url.pathname); url.pathname = '/changed'; return false; },
    url => { seen.push(url.pathname); return false; },
  ]}}, environment);
  let origins = 0, currentUrls = 0, targetReads = 0;
  const input = {
    get origin() { origins++; return environment.origin; },
    get currentUrl() { currentUrls++; return environment.origin + '/app/en/page'; },
  };
  const target = new URL('/app/en/cart?q=1#item', environment.origin);
  const original = target.href;
  target.toString = () => { targetReads++; return original; };
  assert.equal(web.getCanonicalRedirect(target, 'fr', input), '/app/fr/cart?q=1#item');
  assert.deepEqual([origins,currentUrls,targetReads], [1,1,1]);
  assert.deepEqual(seen, ['/app/en/cart','/changed']);
  assert.equal(target.href, original);
  assert.equal(web.getCanonicalRedirect('https://outside.test/cart', 'fr', input), undefined);
  assert.equal(web.getCanonicalRedirect('/app/fr/cart', 'fr', input), undefined);
  const excluded = createWebLocaleI18n(runtime, {routing:{canonical:'redirect'},routes:{exclude:['/private/**']}}, environment);
  assert.equal(excluded.getCanonicalRedirect('/private/cart', 'fr', input), undefined);
});

test('request metadata snapshots direction once per context without caching across requests', () => {
  let calls = 0;
  let reads = 0;
  const web = createWebLocaleI18n({...runtime, get getTextDirection() {
    reads++;
    return () => ++calls === 1 ? 'ltr' : 'rtl';
  }}, {}, environment);
  // Count only request-time direction reads.
  reads = 0;
  const first = createLocaleRequestContext(web, 'fr');
  const second = createLocaleRequestContext(web, 'ar');
  assert.equal(calls, 2);
  assert.equal(reads, 2);
  assert.deepEqual([first.direction, first.textDirection, first.htmlAttrs.dir], ['ltr', 'ltr', 'ltr']);
  assert.deepEqual([second.direction, second.textDirection, second.htmlAttrs.dir], ['rtl', 'rtl', 'rtl']);
  assert.equal(localizeLinkHref(web, '/app/en/cart', first.locale), '/app/fr/cart');
  assert.equal(localizeLinkHref(web, '/app/en/cart', second.locale), '/app/ar/cart');
  for (const context of [web,first,second]) {
    for (const name of ['shouldLocalizeHref','shouldLocalizeLink','localizeHrefAttribute','localizeLinkHref']) {
      assert.equal(Object.hasOwn(context,name),false,name);
    }
  }
});


test('alternate links are explicit and preserve URL, request, and prefix semantics', () => {
  const expectedPaths={
    always:['/app/en/fr/shop','/app/fr/fr/shop','/app/ar/fr/shop','/app/en/fr/shop'],
    'except-default':['/app/fr/shop','/app/fr/fr/shop','/app/ar/fr/shop','/app/fr/shop'],
    never:Array(4).fill('/app/en/fr/shop'),
  };
  for(const prefix of ['always','except-default','never']) {
    const web=createWebLocaleI18n(runtime,{routing:{localePrefix:prefix}},environment);
    const url=new URL('https://example.test/app/en/fr/shop?q=1#part');
    const original=url.href;
    let reads=0,originReads=0;
    url.toString=()=>{reads++;return original;};
    const input={get origin(){originReads++;return 'https://example.test';}};
    assert.deepEqual(alternateLinks(web,url,input),['en','fr','ar','x-default'].map((hreflang,index)=>({
      rel:'alternate',hreflang,href:'https://example.test'+expectedPaths[prefix][index]+'?q=1#part',
    })));
    assert.equal(url.href,original);
    assert.equal(reads,1,'snapshot the supplied URL once');
    assert.equal(originReads,runtime.locales.length+2,'preserve input observations for each URL operation');
    assert.equal('alternateLinks' in web,false);
    assert.equal('alternateLinks' in createLocaleRequestContext(web,'fr',input),false);
    for(const href of ['https://external.test/fr/shop','mailto:help@example.test']) {
      assert.ok(alternateLinks(web,href).every(link=>link.href===href));
    }
    assert.throws(()=>alternateLinks(web,'http://['),{name:'TypeError',message:'Linguini: invalid URL'});
  }
  const web=createWebLocaleI18n(runtime,{},{base:'/app'});
  const input={url:'https://request.test/app/en/shop'};
  assert.deepEqual(alternateLinks(web,'/app/en/shop',input).map(link=>link.href),[
    'https://request.test/app/shop','https://request.test/app/fr/shop','https://request.test/app/ar/shop','https://request.test/app/shop',
  ]);
});


test('cookie resolution accepts framework reads without re-parsing stale headers', () => {
  const web=createWebLocaleI18n(runtime,{locale:{sources:[cookieLocale({name:'LANG'})]}},environment);
  const input={getCookie:name=>{assert.equal(name,'LANG');return 'fr';}};
  Object.defineProperty(input,'cookie',{get(){throw Error('raw cookie header must not be read');}});
  assert.equal(web.resolveLocaleSync(input),'fr');
  assert.equal(web.resolveLocaleSync({getCookie:()=>undefined,cookie:'LANG=fr'}),'en');
  const failure=new Error('cookie getter');
  assert.throws(()=>web.resolveLocaleSync({getCookie(){throw failure;}}),error=>error===failure);
});

test('raw locale cookies preserve the first match and decode only its value', () => {
  const web=createWebLocaleI18n({
    ...runtime,
    normalizeLocale(value) {
      if (value === 'a=b;c') return 'fr';
      if (value === '') return 'ar';
    },
  },{locale:{sources:[cookieLocale({name:'LANG'})]}},environment);
  for (const [cookie,locale] of [
    ['broken=%GG; LANGUAGE=en; LANG=a%3Db%3Bc; LANG=ar','fr'],
    ['ignored=%GG; LANG=a=b%3Bc','fr'],
    [' ;\tLANG=fr ; LANG=ar','fr'],
    ['LANG=%GG; LANG=fr','en'],
    ['LANG ; LANG=fr','ar'],
    ['LANG=; LANG=fr','ar'],
    ['LANG =fr; LANG=ar','ar'],
    ['LANGUAGE=fr; lang=ar','en'],
  ]) assert.equal(web.resolveLocaleSync({cookie}),locale,cookie);
});
