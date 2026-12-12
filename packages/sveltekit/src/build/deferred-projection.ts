import MagicString from 'magic-string';
import type {Rollup} from 'vite';

type Statements = ReturnType<Rollup.PluginContext['parse']>['body'];

function positioned(node:object): node is {start:number;end:number} {
  return 'start' in node && typeof node.start === 'number' && 'end' in node && typeof node.end === 'number';
}

// Vite recognizes destructured imports before adding its preload wrapper.
// Only collapse a complete, straight-line function returning one immediate read.
// Delayed reads, method receivers and escaped namespaces must stay live.
function projection(body: Statements) {
  const first = body[0];
  const last = body.at(-1);
  if (body.length < 2 || first.type !== 'VariableDeclaration' || first.kind !== 'const'
    || last?.type !== 'ReturnStatement' || last.argument?.type !== 'MemberExpression') return;
  const member = last.argument;
  if (member.computed || member.object.type !== 'Identifier' || member.property.type !== 'Identifier'
    || !/^[a-zA-Z_$][\w$]*$/.test(member.property.name) || member.property.name === '__proto__') return;
  const {id,init:awaited} = first.declarations[0];
  if (id.type !== 'Identifier') return;
  if (awaited?.type !== 'AwaitExpression' || awaited.argument.type !== 'ImportExpression'
    || awaited.argument.options || awaited.argument.source.type !== 'Literal'
    || typeof awaited.argument.source.value !== 'string' || !awaited.argument.source.value.startsWith('.')) return;
  let binding: string | undefined;
  for (const statement of body.slice(0,-1)) {
    if (statement.type !== 'VariableDeclaration' || statement.kind !== 'const') return;
    for (const {id,init} of statement.declarations) {
      if (id.type !== 'Identifier') return;
      if (binding && (init?.type !== 'Identifier' || init.name !== binding)) return;
      binding = id.name;
    }
  }
  if (member.object.name !== binding || !positioned(first) || !positioned(awaited) || !positioned(last)) return;
  return {first,awaited,last,local:id.name,property:member.property.name};
}

export function projectDeferredReads(context:Pick<Rollup.PluginContext,'parse'>,code:string) {
  if (!code.includes('await') || !code.includes('import(') || !code.includes('return')) return;
  const pending: unknown[] = [context.parse(code)];
  let magic: MagicString | undefined;
  while (pending.length) {
    const node = pending.pop() as {type?:string;async?:boolean;body?:{type:string;body:Statements}} | undefined;
    if (!node?.type) continue;
    if (node.async && node.body?.type === 'BlockStatement') {
      const read = projection(node.body.body);
      if (read) {
        const {first,awaited,last,local,property} = read;
        const removed = code.slice(first.start,awaited.start) + code.slice(awaited.end,last.end);
        if (!removed.includes('/') && !removed.includes('\\') && /^[\w$]+$/.test(local)) {
          magic ??= new MagicString(code);
          magic.overwrite(first.start,awaited.start,`const {${property}: ${local}} = `);
          magic.overwrite(awaited.end,last.end,`; return ${local};`);
          continue;
        }
      }
    }
    for (const child of Object.values(node)) {
      if (Array.isArray(child)) pending.push(...child);
      else if (child && typeof child === 'object') pending.push(child);
    }
  }
  if (magic) return {code:magic.toString(),map:magic.generateMap({hires:true})};
}
