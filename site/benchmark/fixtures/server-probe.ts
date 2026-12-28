const samples: Record<string, string> = SAMPLE_PATHS;
const propComponents = new Set<string>(PROP_COMPONENTS);

function importMessages(componentPath: string) {
  const sample = samples[path.basename(componentPath)];
  const bindings = JSON.stringify(path.resolve("./BINDINGS"));
  const messages = sample
    ? "import messages from " + JSON.stringify(path.resolve(sample))
    : "const messages = {}";
  if (propComponents.has(path.basename(componentPath))) return messages;
  return `import { MessagesProvider } from ${bindings};
    ${messages}`;
}

function renderComponent(componentPath: string) {
  return propComponents.has(path.basename(componentPath))
    ? "<Component messages={messages} />"
    : "<MessagesProvider value={messages}><Component /></MessagesProvider>";
}
