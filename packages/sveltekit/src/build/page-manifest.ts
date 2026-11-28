/** Emit build-selected page assets as prototype-free dictionaries at both lookup levels. */
export function pageManifestSource(manifest: Readonly<Record<string,Readonly<Record<string,string>>>>): string {
  const pages=Object.entries(manifest).map(([route,locales]): [string,string] => [route,
    recordSource(Object.entries(locales).map(([locale,file])=>[locale,JSON.stringify(file)])),
  ]);
  return `export const payloads = ${recordSource(pages)};\n`;
}

function recordSource(entries: readonly [string,string][]): string {
  const fields=entries.map(([key,value])=>{
    const name=JSON.stringify(key);
    return `${key==='__proto__'?`[${name}]`:name}:${value}`;
  });
  return `{${['__proto__:null',...fields].join(',')}}`;
}
