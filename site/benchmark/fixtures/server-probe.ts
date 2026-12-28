const samples: Record<string, string> = SAMPLE_PATHS;

function importMessages(componentPath: string) {
  const sample = samples[path.basename(componentPath)];
  const bindings = JSON.stringify(path.resolve("./BINDINGS"));
  const messages = sample
    ? "import messages from " + JSON.stringify(path.resolve(sample))
    : "const messages = {}";
  return `import { MessagesProvider } from ${bindings};
    ${messages}`;
}
