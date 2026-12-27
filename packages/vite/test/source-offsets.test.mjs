import assert from "node:assert/strict";
import test from "node:test";
import { sourceOffsets } from "../src/source-offsets.js";

test("source offsets preserve UTF-16 boundaries in either lookup order", () => {
  for (const source of [
    "", "a".repeat(256), "a".repeat(127) + "ж好🙂".repeat(57),
    "🙂".repeat(64), "a".repeat(125) + "🙂".repeat(100),
    "\uFEFF{e\u0301}\r\n\uD800\n\uDFFF | مثال",
  ]) {
    const bytes = Buffer.from(source);
    const convert = sourceOffsets(bytes, source, "app.svelte");
    const expected = new Map([[0, 0]]);
    let byte = 0;
    let column = 0;
    for (const character of source) {
      byte += Buffer.byteLength(character);
      column += character.length;
      expected.set(byte, column);
    }
    for (let offset = bytes.length; offset >= 0; offset--) {
      if (expected.has(offset)) {
        assert.equal(convert(offset), expected.get(offset));
      } else {
        assert.throws(() => convert(offset), /UTF-8 boundary in app\.svelte/);
      }
    }
    for (const [offset, index] of expected) assert.equal(convert(offset), index);
    for (const invalid of [-1, bytes.length + 1, 0.5, NaN, "0", undefined]) {
      assert.throws(() => convert(invalid), /UTF-8 boundary in app\.svelte/);
    }
  }
});
