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
