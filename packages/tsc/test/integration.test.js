import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import { EventEmitter } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { after, test } from "node:test";
import { runTypeScript } from "../src/index.js";
import {runPnpm} from '../../scripts/pnpm-command.mjs';

const repository = fileURLToPath(new URL("../../../", import.meta.url));
const command = process.env.LINGUINI_COMMAND ?? path.join(repository, "target/debug", process.platform === "win32" ? "linguini.exe" : "linguini");
if (!process.env.LINGUINI_COMMAND) {
  const built = spawnSync("cargo", ["build", "--locked", "-p", "linguini-cli"], { cwd: repository, encoding: "utf8" });
  assert.equal(built.status, 0, built.stderr);
}
const temporary = mkdtempSync(path.join(repository, "target/tsc-integration-"));
after(() => rmSync(temporary, { recursive: true, force: true }));
let sequence = 0;

function write(root, file, value) {
  const destination = path.join(root, file);
  mkdirSync(path.dirname(destination), { recursive: true });
  writeFileSync(destination, value);
}

function fixture(options = {}) {
  const root = path.join(temporary, String(sequence++));
  mkdirSync(root);
  write(root, "package.json", '{"type":"module"}');
  write(root, "linguini.toml", `[project]\nname = "tsc"\ndefault_locale = "en"\nlocales = ["en", "fr"]\n[paths]\nschema = "schema"\nlocale = "locale"\n[targets.ts]\nout = "src/generated"\ndeclaration = true\ngitignore = false\n`);
  write(root, "schema/main.lgs", "greeting(name: String)\n");
  write(root, "locale/main/en.lgl", "greeting = Hello {name}\n");
  write(root, "locale/main/fr.lgl", "greeting = Bonjour {name}\n");
  write(root, "base.json", JSON.stringify({ compilerOptions: {
    strict: true, allowJs: false, module: "NodeNext", moduleResolution: "NodeNext", target: "ES2022",
    rootDir: "src", outDir: "dist", sourceMap: true, incremental: true, ...options,
  } }));
  write(root, "tsconfig.json", JSON.stringify({ extends: "./base.json", include: ["src/**/*.ts"] }));
  write(root, "src/app.ts", `import { createLinguini, prepareLinguini } from "./generated/index.js";
import type { Locale } from "./generated/index.js";
export async function greet(locale: Locale) {
  await prepareLinguini(locale);
  return createLinguini(locale).main.greeting({ name: "Ada" });
}
if (false) {
  // @ts-expect-error Generated declarations retain exact named arguments.
  createLinguini("en").main.greeting({ name: 42 });
  // @ts-expect-error Locale names remain finite without allowJs.
  createLinguini("de");
}
console.log(await greet("fr"));
`);
  return root;
}

function compile(root, args = [], options = {}) {
  const diagnostics = [];
  const result = runTypeScript(args, { cwd: root, command, nativeArgs: ["build", "--format", "json"], reportDiagnostic: (error) => diagnostics.push(error), ...options });
  assert.equal(result.status, 0, diagnostics.map((item) => JSON.stringify(item.messageText)).join("\n"));
  return result;
}

function pnpm(args, cwd) {
  return runPnpm(args,cwd);
}

function execute(root, file = "dist/app.js") {
  const result = spawnSync(process.execPath, [path.join(root, file)], { cwd: root, encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.trim();
}

test("strict tsc builds execute native JS with rebased maps and inferred or explicit rootDir", () => {
  for (const inferred of [false, true]) {
    const root = fixture(inferred ? { rootDir: undefined } : {});
    if (inferred) {
      write(root, "root.ts", "export {};\n");
      write(root, "tsconfig.json", JSON.stringify({ extends: "./base.json", include: ["src/**/*.ts", "root.ts"] }));
    }
    compile(root);
    const output = inferred ? "dist/src" : "dist";
    assert.equal(execute(root, `${output}/app.js`), "Bonjour Ada");
    assert(existsSync(path.join(root, output, "generated/index.d.ts")));
    const mapFile = path.join(root, output, "generated/locales/fr.js.map");
    const map = JSON.parse(readFileSync(mapFile, "utf8"));
    assert(map.sources.length > 0);
    for (const source of map.sources) {
      assert(!path.isAbsolute(source));
      assert(!source.includes("\\"));
      assert(existsSync(path.resolve(path.dirname(mapFile), source)), source);
    }
  }
});

test("fresh native message forms retain declarations and maps without allowJs in NodeNext and Bundler", () => {
  for (const resolution of ["NodeNext", "Bundler"]) {
    const root = fixture({moduleResolution: resolution, module: resolution === "NodeNext" ? "NodeNext" : "ESNext"});
    write(root, "schema/main.lgs", `enum Mode { receipt }
type WeekStamp = Date @date(calendar = "iso8601", skeleton = "yw")
type StampAlias = WeekStamp
greeting(name: String)
nested { title }
receipt(value: StampAlias, count: Number, mode: Mode)
`);
    const body = `form Count(Plural) { one => ONE
  _ => MANY
}
fn Echo(value: String) { _ => {value} }
impl Mode { receipt { form label(Plural) { one => item
  _ => items
} } }
receipt = {Count(count)}|{Echo(count @number(style = "engineering"))}|{value}|{mode.label(count)}|{fn(Plural(count)) { one => INLINE_ONE
  _ => INLINE_MANY
}}
`;
    write(root, "locale/main/en.lgl", "greeting = Hello {name}\nnested {\n  title = BASE_READY\n}\n" + body);
    write(root, "locale/main/fr.lgl", "greeting = Bonjour {name}\n" + body);
    write(root, "src/app.ts", `import {createLinguini, prepareLinguini, createLinguiniProvider, configureLinguini, isLocale, normalizeLocale, getTextDirection} from './generated/index.js';
import type {Locale} from './generated/index.js';
const en = createLinguini('en');
const date = new Date('2021-01-01');
const expected = 'MANY|2E0|week 53 of 2020|items|INLINE_MANY';
const positional: string = en.main.receipt(date, 2n, 'receipt');
const named: string = en.main.receipt({value: '2021-01-01', count: '2', mode: 'receipt'});
if (positional !== expected || named !== expected) throw Error(positional + ' / ' + named);
const locale: Locale = 'fr';
await prepareLinguini(locale);
const fr = createLinguini(locale);
const title: string = fr.main.nested.title;
if (title !== 'BASE_READY') throw Error(title);
if (fr.main.greeting({name:'Ada'}) !== 'Bonjour Ada') throw Error('wrong locale');
const provider = createLinguiniProvider({getLocale: () => 'en'});
if (provider.main.nested.title !== title) throw Error('wrong provider');
const configured = configureLinguini({language: () => locale});
if (configured.main.greeting('Ada') !== 'Bonjour Ada') throw Error('wrong configured provider');
if (configureLinguini({language:'en'}) !== en) throw Error('wrong static configuration');
const legacy = createLinguiniProvider({resolveLanguage: () => locale});
if (legacy.main.nested.title !== title) throw Error('wrong resolver alias');
const candidate: unknown = 'en';
if (isLocale(candidate)) {const supported: Locale = candidate; void supported;}
if (normalizeLocale(candidate) !== 'en' || getTextDirection('en') !== 'ltr') throw Error('wrong metadata');
for (const unknown of ['constructor', '__proto__', 'CONSTRUCTOR', null, 42]) {
  if (normalizeLocale(unknown) !== undefined || isLocale(unknown)) throw Error('inherited or invalid locale accepted');
}
for (const [alias,locale] of [['EN','en'],['en-AU','en'],['en-US','en'],['en-GB','en'],['FR-latn','fr'],['fr-FR','fr'],['fr-CH','fr']]) {
  const normalized=normalizeLocale(alias);
  if (normalized === undefined || normalized !== locale || isLocale(alias)) throw Error('locale alias narrowed without normalization');
  if (createLinguini(normalized).main.greeting('Ada') !== (locale==='en'?'Hello Ada':'Bonjour Ada')) throw Error('wrong normalized messages');
}
if (fr.main.receipt(date, 2, 'receipt') !== 'MANY|2E0|semaine 53 de 2020|items|INLINE_MANY') throw Error('wrong localized forms');
if (false) {
  // @ts-expect-error Catalog namespaces remain readonly on both type surfaces.
  en.main = en.main;
  // @ts-expect-error Message callables remain readonly on both type surfaces.
  en.main.receipt = en.main.receipt;
  // @ts-expect-error Parameterless values remain readonly on both type surfaces.
  en.main.nested.title = 'changed';
  // @ts-expect-error Provider callbacks retain finite locale results.
  createLinguiniProvider({getLocale: () => 'de'});
  // @ts-expect-error Configured language callbacks retain finite locale results.
  configureLinguini({language: () => 'de'});
  // @ts-expect-error Configuration requires a language.
  configureLinguini({});
  // @ts-expect-error Direction lookup retains finite locale inputs.
  getTextDirection('de');
  // @ts-expect-error Native Date inputs reject booleans.
  en.main.receipt(true, 2, 'receipt');
  // @ts-expect-error Numeric inputs reject Date objects.
  en.main.receipt(date, date, 'receipt');
  // @ts-expect-error Enum arguments remain finite.
  en.main.receipt(date, 2, 'other');
  // @ts-expect-error Named arguments remain required.
  en.main.receipt({value: date, count: 2});
  // @ts-expect-error Extra named arguments remain rejected.
  en.main.receipt({value: date, count: 2, mode: 'receipt', extra: true});
  // @ts-expect-error Parameterless messages remain values.
  en.main.nested.title();
  // @ts-expect-error Locale names remain finite.
  createLinguini('de');
}
console.log(${JSON.stringify(resolution)});
`);
    compile(root);
    assert.equal(execute(root), resolution);
    const generated = path.join(root, "dist/generated");
    const files = fs.readdirSync(generated, {recursive: true});
    assert(!files.some(file => file.endsWith(".ts") && !file.endsWith(".d.ts")), "native generation must not emit TypeScript runtime implementations");
    for (const [file, extension] of [["locales/en/main.js.map", ".lgl"], ["locales/en/main.d.ts.map", ".lgs"]]) {
      const mapFile = path.join(generated, file);
      const map = JSON.parse(readFileSync(mapFile, "utf8"));
      assert(map.sources.some(source => source.endsWith(extension)), `${resolution}/${file} source identity`);
      for (const source of map.sources) {
        assert(!path.isAbsolute(source));
        assert(!source.includes("\\"));
        assert(existsSync(path.resolve(path.dirname(mapFile), source)), source);
      }
    }
    // Check the same application against freshly generated JSDoc without adjacent declarations.
    const nativeConfig = path.join(root, "linguini.toml");
    write(root, "linguini.toml", readFileSync(nativeConfig,"utf8").replace("declaration = true", "declaration = false"));
    const base = JSON.parse(readFileSync(path.join(root,"base.json"),"utf8"));
    Object.assign(base.compilerOptions,{allowJs:true,checkJs:true,noEmit:true});
    write(root,"base.json",JSON.stringify(base));
    compile(root);
    assert(!existsSync(path.join(root,"src/generated/index.d.ts")), "JSDoc validation must not resolve a declaration companion");
    assert(!existsSync(path.join(root,"src/generated/locales/en/main.d.ts")), "namespace declarations must also be absent");

  }
});

test("noEmit and emitDeclarationOnly prepare source types without runtime output", () => {
  for (const flags of [["--noEmit"], ["--declaration", "--emitDeclarationOnly"]]) {
    const root = fixture();
    compile(root, flags);
    assert(existsSync(path.join(root, "src/generated/index.d.ts")));
    assert(!existsSync(path.join(root, "dist/generated/index.js")));
    assert(!existsSync(path.join(root, "dist/app.js")));
    assert.equal(existsSync(path.join(root, "dist/generated/index.d.ts")), !flags.includes("--noEmit"));
  }
});

test("source-file command lines retain TypeScript's inferred output layout", () => {
  for (const explicitRoot of [false,true]) {
    const root = fixture();
    compile(root, ["src/app.ts", "--strict", "--module", "NodeNext", "--moduleResolution", "NodeNext", "--target", "ES2022", "--outDir", "dist", ...(explicitRoot ? ["--rootDir","src"] : [])]);
    assert.equal(execute(root), "Bonjour Ada");
  }
});

test("type errors prevent runtime delivery and preserve diagnostic failure", () => {
  const root = fixture({ noEmitOnError: true });
  write(root, "src/invalid.ts", "const message: string = 42;\n");
  const diagnostics = [];
  const result = runTypeScript([], { cwd: root, command, nativeArgs: ["build", "--format", "json"], reportDiagnostic: (error) => diagnostics.push(error) });
  assert.equal(result.status, 1);
  assert(diagnostics.some((item) => item.code === 2322));
  assert(!existsSync(path.join(root, "dist/generated/index.js")));
  assert(!existsSync(path.join(root, "dist/app.js")));
});

test("separate declarationDir delivers resolvable generated types without duplicate JS", () => {
  const root = fixture({ declaration: true, declarationDir: "types" });
  compile(root);
  assert.equal(execute(root), "Bonjour Ada");
  assert(existsSync(path.join(root, "types/generated/index.d.ts")));
  assert(!existsSync(path.join(root, "types/generated/index.js")));
  write(root, "src/types-consumer.ts", `import type { greet } from "../types/app.js";
const locale: Parameters<typeof greet>[0] = "fr";
// @ts-expect-error Emitted declaration imports keep the finite locale type.
const invalid: Parameters<typeof greet>[0] = "de";
void [locale, invalid];
`);
  compile(root, ["--noEmit"]);
});

test("solution builds refresh message-only changes and missing runtime output despite up-to-date TS", () => {
  const root = fixture({ composite: true, declaration: true });
  write(root, "solution.json", JSON.stringify({ files: [], references: [{ path: "./tsconfig.json" }] }));
  compile(root, ["--build", "solution.json"]);
  assert.equal(execute(root), "Bonjour Ada");
  const application = path.join(root, "dist/app.js");
  const before = statSync(application).mtimeMs;
  const declarations = statSync(path.join(root, "src/generated/locales/fr.d.ts")).mtimeMs;
  write(root, "locale/main/fr.lgl", "greeting = Salut {name}\n");
  compile(root, ["--build", "solution.json"]);
  assert.equal(execute(root), "Salut Ada");
  assert.equal(statSync(application).mtimeMs, before, "TypeScript app output should remain up to date");
  assert.equal(statSync(path.join(root, "src/generated/locales/fr.d.ts")).mtimeMs, declarations);
  rmSync(path.join(root, "dist/generated"), { recursive: true });
  compile(root, ["--build", "solution.json"]);
  assert.equal(execute(root), "Salut Ada");
  assert.equal(statSync(application).mtimeMs, before);
});

test("a packed installation provides its executable, public types, and runnable output", () => {
  const root = fixture();
  const archive = path.join(root, "linguini-tsc.tgz");
  const packed = pnpm(["pack", "--out", archive], fileURLToPath(new URL("../", import.meta.url)));
  assert.equal(packed.status, 0, packed.stderr);
  write(root, "package.json", JSON.stringify({ type: "module", private: true, dependencies: {
    "@antepodeum/linguini-tsc": `file:${archive.replaceAll("\\", "/")}`,
    typescript: "6.0.3",
  } }));
  const projectArchive = path.join(root, "linguini-project.tgz");
  const projectPackage = pnpm(["pack", "--out", projectArchive], fileURLToPath(new URL("../../../packages/project/", import.meta.url)));
  assert.equal(projectPackage.status, 0, projectPackage.stderr);
  write(root, "pnpm-workspace.yaml", `overrides:\n  '@antepodeum/linguini-project': ${JSON.stringify(`file:${projectArchive.replaceAll("\\", "/")}`)}\n`);
  const installed = pnpm(["install", "--prefer-offline", "--ignore-scripts"], root);
  assert.equal(installed.status, 0, installed.stderr + installed.stdout);
  write(root, "src/api.ts", `import type { LinguiniTypeScriptOptions } from "@antepodeum/linguini-tsc";
const options: LinguiniTypeScriptOptions = { cwd: ".", command: "linguini", reportError: (error) => error.message };
// @ts-expect-error Diagnostic reporters receive typed TypeScript diagnostics.
const wrong: LinguiniTypeScriptOptions = { reportDiagnostic: (error: string) => error };
void [options, wrong];
`);
  const executable = path.join(root, "node_modules/@antepodeum/linguini-tsc/bin/linguini-tsc.js");
  const built = spawnSync(process.execPath, [executable, "--project", "tsconfig.json"], { cwd: root, encoding: "utf8", env: { ...process.env, LINGUINI_COMMAND: command } });
  assert.equal(built.status, 0, built.stderr + built.stdout);
  assert.equal(execute(root), "Bonjour Ada");
});

test("referenced applications and libraries deliver their own native runtimes", async () => {
  const library = fixture({ composite: true, declaration: true, noEmitOnError: true });
  const application = fixture({ composite: true, declaration: true, noEmitOnError: true });
  write(library, "src/app.ts", readFileSync(path.join(library, "src/app.ts"), "utf8").replace('console.log(await greet("fr"));', ""));
  write(application, "tsconfig.json", JSON.stringify({ extends: "./base.json", include: ["src/**/*.ts"], references: [{ path: `../${path.basename(library)}` }] }));
  write(application, "src/app.ts", readFileSync(path.join(application, "src/app.ts"), "utf8") + `\nimport { greet as libraryGreeting } from "../../${path.basename(library)}/dist/app.js";\nconsole.log(await libraryGreeting("fr"));\n`);
  compile(application, ["--build"]);
  assert.equal(execute(application), "Bonjour Ada\nBonjour Ada");
  const before = statSync(path.join(application, "dist/app.js")).mtimeMs;
  write(library, "locale/main/fr.lgl", "greeting = Bibliotheque {name}\n");
  compile(application, ["--build"]);
  assert.equal(execute(application), "Bonjour Ada\nBibliotheque Ada");
  assert.equal(statSync(path.join(application, "dist/app.js")).mtimeMs, before);
  const diagnostics = [];
  const watcher = compile(application, ["--build", "--watch"], { reportDiagnostic: (error) => diagnostics.push(error) });
  try {
    write(application, "src/invalid.ts", "const value: string = 42;\n");
    await eventually(() => diagnostics.some((error) => error.code === 2322));
    write(application, "locale/main/fr.lgl", "greeting = Nouveau {name}\n");
    await eventually(() => readFileSync(path.join(application, "src/generated/locales/fr/main.js"), "utf8").includes("Nouveau"));
    assert.equal(execute(application), "Bonjour Ada\nBibliotheque Ada", "An invalid solution must retain its last successful runtime");
    rmSync(path.join(application, "src/invalid.ts"));
    await eventually(() => readFileSync(path.join(application, "dist/generated/locales/fr/main.js"), "utf8").includes("Nouveau"));
    assert.equal(execute(application), "Nouveau Ada\nBibliotheque Ada");
  } finally { watcher.close(); }
});

async function eventually(predicate) {
  const deadline = Date.now() + 15_000;
  while (!predicate()) {
    if (Date.now() >= deadline) throw new Error("Watch output did not update before the deadline");
    await new Promise((resolve) => setTimeout(resolve, 40));
  }
}

test("watch and solution-watch deliver text-only edits, recover from native errors, and close", async () => {
  for (const solution of [false, true]) {
    const root = fixture(solution ? { composite: true, declaration: true } : {});
    const nativeErrors = [];
    const diagnostics = [];
    write(root, "linguini.config.mjs", "throw new Error('native compiler must not evaluate runtime configuration');");
    const result = compile(root, solution ? ["--build", "--watch"] : ["--watch"], { reportError: (error) => nativeErrors.push(error), reportDiagnostic: diagnostic => diagnostics.push(diagnostic) });
    try {
      assert.equal(execute(root), "Bonjour Ada");
      assert.ok(!existsSync(path.join(root, "dist/generated/web.js")));
      const application = statSync(path.join(root, "dist/app.js")).mtimeMs;
      write(root, "locale/main/fr.lgl", "greeting = Salut {name}\n");
      await eventually(() => readFileSync(path.join(root, "dist/generated/locales/fr/main.js"), "utf8").includes("Salut"));
      assert.equal(execute(root), "Salut Ada");
      assert.equal(statSync(path.join(root, "dist/app.js")).mtimeMs, application);
      write(root, "locale/main/fr.lgl", "greeting = {\n");
      await eventually(() => nativeErrors.length > 0);
      assert.equal(execute(root), "Salut Ada", "A failed native rebuild must retain the last valid runtime");
      write(root, "locale/main/fr.lgl", "greeting = Encore {name}\n");
      await eventually(() => readFileSync(path.join(root, "dist/generated/locales/fr/main.js"), "utf8").includes("Encore"));
      assert.equal(execute(root), "Encore Ada");
      write(root, "schema/secondary.lgs", "farewell\n");
      write(root, "locale/secondary/en.lgl", "farewell = Bye\n");
      await eventually(() => readFileSync(path.join(root, "dist/generated/messages.d.ts"), "utf8").includes("secondary"));
      assert.equal(execute(root), "Encore Ada");
      rmSync(path.join(root, "schema/secondary.lgs"));
      rmSync(path.join(root, "locale/secondary"), { recursive: true });
      await eventually(() => !readFileSync(path.join(root, "dist/generated/messages.d.ts"), "utf8").includes("secondary"));
      const base = JSON.parse(readFileSync(path.join(root, "base.json"), "utf8"));
      base.compilerOptions.outDir = "updated-dist";
      write(root, "base.json", JSON.stringify(base));
      await eventually(() => existsSync(path.join(root, "updated-dist/app.js")) && existsSync(path.join(root, "updated-dist/generated/index.js"))).catch(error => {
        const state = {
          mode: solution ? "solution-watch" : "watch",
          app: existsSync(path.join(root, "updated-dist/app.js")),
          runtime: existsSync(path.join(root, "updated-dist/generated/index.js")),
          diagnostics: diagnostics.slice(-5).map(item => item.messageText),
        };
        error.message += ` (${JSON.stringify(state)})`;
        throw error;
      });
      assert.equal(execute(root, "updated-dist/app.js"), "Encore Ada");
    } finally { result.close(); }
  }
});

test("watch and solution-watch reconfigure output when filesystem events are silently lost", async context => {
  context.mock.method(fs, "watch", () => {
    const watcher = new EventEmitter();
    watcher.close = () => {};
    return watcher;
  });
  for (const solution of [false, true]) {
    const root = fixture(solution ? { composite: true, declaration: true } : {});
    const errors = [];
    const result = compile(root, solution ? ["--build", "--watch"] : ["--watch"], {
      reportError: error => errors.push(error),
    });
    try {
      assert.equal(execute(root), "Bonjour Ada");
      const config = JSON.parse(readFileSync(path.join(root, "base.json"), "utf8"));
      config.compilerOptions.outDir = "updated-dist";
      write(root, "base.json", JSON.stringify(config));
      await eventually(() => existsSync(path.join(root, "updated-dist/app.js"))
        && existsSync(path.join(root, "updated-dist/generated/index.js")));
      assert.equal(execute(root, "updated-dist/app.js"), "Bonjour Ada");
      assert.deepEqual(errors, []);
    } finally { result.close(); }
  }
});
