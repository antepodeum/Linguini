import assert from "node:assert/strict";
import {fileURLToPath} from "node:url";
import {test} from "node:test";
import {pageFormPlugin, validateFormTables} from "../src/form-payloads.js";

test("page tables require a form owner and use the actual implementation locale of each root", () => {
  const module = fileURLToPath(import.meta.url);
  const messages = new Map([
    ["label", {locales:new Map([["en",{}],["fr",{}]])}],
    ["color", {locales:new Map([["en",{}]])}],
    ["copy", {locales:new Map([["en",{}]])}]
  ]);
  const options = {
    messages, context:"fixture", resolvePath:name => name === "form.js" ? module : name,
    semantics:[{locale:"en",kind:"form",module}, {locale:"en",kind:"function",module:"fn.js"}]
  };
  const tables = {__lgl_attr_label:["label","copy"],__lgl_attr_color:["color"]};
  const formTables = validateFormTables({"form.js":tables},options);
  const manifest = {messages,baseLocale:"en",formTables};
  assert.equal(validateFormTables(undefined,options).size,0);
  assert.equal(pageFormPlugin(manifest,["label","color"],"fr"),undefined);
  assert.ok(pageFormPlugin(manifest,["label","color"],"en"));
  assert.ok(pageFormPlugin(manifest,["copy","color"],"fr"));
  for (const invalid of [
    {"fn.js":tables}, {"missing.js":tables}, {"form.js":{"__lgl_attr_label":["label"]}},
    ...[[],["missing"],["label","label"],null].map(roots => ({"form.js":{...tables,__lgl_attr_label:roots}}))
  ]) {
    assert.throws(() => validateFormTables(invalid,options), /fixture\.form_tables/);
  }
});
