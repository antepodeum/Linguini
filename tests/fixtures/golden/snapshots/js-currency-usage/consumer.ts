import {message} from "./standalone.js";
const positional: string = message("1.25", 1.25, "receipt");
const named: string = message({value: 1.25, amount: "1.25", mode: "receipt"});
// @ts-expect-error Invalid numeric input.
message(true, 1.25, "receipt");
// @ts-expect-error Unknown enum variant.
message(1.25, 1.25, "other");
// @ts-expect-error Missing named argument.
message({value: 1.25, mode: "receipt"});
void [positional, named];

import {namedMessageArgs,normalizeMessageArgs} from "./shared.js";
const record = namedMessageArgs(1, {amount: 1}, ["amount"]);
if (record) {
  const value: unknown = record.amount;
  // @ts-expect-error Validation does not infer a property value type.
  const text: string = record.amount;
  void [value, text];
}
// @ts-expect-error The argument count is numeric.
namedMessageArgs("1", {}, []);
// @ts-expect-error Keys are required.
namedMessageArgs(1, {});
const readonlyInput: readonly unknown[] = [1];
const readonlyResult = normalizeMessageArgs(readonlyInput, ["amount"]);
// @ts-expect-error Readonly input keeps readonly result typing.
readonlyResult.push(2);
const mutableInput: unknown[] = [1];
normalizeMessageArgs(mutableInput, ["amount"]).push(2);
