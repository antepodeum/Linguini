import assert from 'node:assert/strict';
import {cp,mkdir,mkdtemp,readFile,readdir,rm,writeFile} from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {platformPackage} from '../cli/lib/platform.js';
import {runPnpm} from './pnpm-command.mjs';

const repository=fileURLToPath(new URL('../../',import.meta.url));
const platform=`${process.platform}-${process.arch}`;
const launcherRoot=path.join(repository,'packages/cli');
const manifest=JSON.parse(await readFile(path.join(launcherRoot,'package.json'),'utf8'));
const nativeName=platformPackage(process.platform,process.arch);
const archives=path.resolve(process.argv[2]??path.join(repository,'release'));
const nativeArchive=path.join(archives,`${nativeName.replace('@','').replace('/','-')}-${manifest.version}.tgz`);
await readFile(nativeArchive); // Require the packed artifact, never a source binary.
await mkdir(path.join(repository,'target'),{recursive:true});
const root=await mkdtemp(path.join(repository,'target',`packed-native-${platform}-`));

function run(args,cwd=root) {
  const result=runPnpm(args,cwd);
  assert.equal(result.status,0,`pnpm ${args.join(' ')}\n${result.stdout}\n${result.stderr}`);
  return result.stdout;
}

try {
  run(['pack','--pack-destination',root],launcherRoot);
  const launcherArchive=(await readdir(root)).find(name=>name.endsWith('.tgz'));
  assert.ok(launcherArchive,'the launcher archive must be freshly packed');
  const file=value=>`file:${value.split(path.sep).join('/')}`;
  await cp(path.join(repository,'tests/fixtures/npm-native'),root,{recursive:true});
  await writeFile(path.join(root,'package.json'),JSON.stringify({
    name:'packed-native-consumer',private:true,type:'module',packageManager:manifest.packageManager,
    dependencies:{[manifest.name]:file(path.join(root,launcherArchive))},
  }));
  // Unpublished platforms cannot resolve through the registry. Keep the selected
  // optional dependency and replace only its location with the actual tarball.
  const overrides=Object.keys(manifest.optionalDependencies).map(name=>
    `  ${JSON.stringify(name)}: ${JSON.stringify(name===nativeName?file(nativeArchive):'-')}`);
  await writeFile(path.join(root,'pnpm-workspace.yaml'),`overrides:\n${overrides.join('\n')}\n`);
  run(['install','--offline','--ignore-scripts','--no-frozen-lockfile']);
  assert.equal(run(['exec','linguini','--version']).trim(),`linguini ${manifest.version}`);
  run(['exec','linguini','check','--project',root]);
  run(['exec','linguini','build','--project',root]);
  const runtime=await import(pathToFileURL(path.join(root,'generated/index.js')).href);
  const en=runtime.createLinguini('en');
  assert.equal(en.main.title,'Packed compiler');
  assert.equal(en.main.greet('Ada'),'Hello Ada');
  assert.equal(en.main.greet({name:'Ada'}),'Hello Ada');
  assert.equal(en.main.percent(0.25),'25%');
  await runtime.prepareLinguini('fr');
  const fr=runtime.createLinguini('fr');
  assert.equal(fr.main.title,'Compilateur installé');
  assert.equal(fr.main.greet('Ada'),'Bonjour Ada');
  assert.equal(fr.main.percent(0.25),'25 %');
  const sourceMap=JSON.parse(await readFile(path.join(root,'generated/locales/en/main.js.map'),'utf8'));
  assert.ok(sourceMap.sources.some(source=>source.endsWith('main/en.lgl')));
  assert.ok(sourceMap.sourcesContent.some(source=>source.includes('greet = Hello {name}')));
  console.log(`Verified installed npm compiler, native ${platform}, generated calls, locale loading, CLDR formatting, and source provenance.`);
} finally {
  await rm(root,{recursive:true,force:true});
}
