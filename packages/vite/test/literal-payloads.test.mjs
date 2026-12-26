import assert from "node:assert/strict";
import test from "node:test";
import { parseAst } from "vite";
import { specializeForms } from "../src/literal-payloads.js";

test("a single gender projection narrows agreement without touching other callers", () => {
  const code = `
    const __lgl_attr_gender = {apple:{gender:"neuter"},pear:{gender:"female"}};
    function delivered(count, gender) {
      if (count !== 1) return "plural";
      switch (String(gender)) {
        case "neuter": return "unused";
        case "female": return "selected";
        default: throw new Error();
      }
    }
    function delivery() {
      const __lgl_named_args = null;
      const fruit = __lgl_named_args ? __lgl_named_args.fruit : arguments[0];
      return delivered(arguments[1], __lgl_attr_gender[fruit].gender);
    }
    const messages = {0:delivery};`;
  const literal = new Map([[0, [new Map([[0, "pear"]])]]]);
  const specialize = source => specializeForms(parseAst(source), source, literal)?.toString() ?? source;
  const output = specialize(code);
  assert.doesNotMatch(output, /apple|neuter|unused/);
  assert.match(output, /plural/);
  assert.match(output, /selected/);
  assert.match(specialize(code + 'delivered(1, "neuter");'), /unused/);
  assert.match(specialize(code + 'use(__lgl_attr_gender);'), /apple/);
});
