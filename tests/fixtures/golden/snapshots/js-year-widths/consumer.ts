import {message} from "./standalone.js";
const positional: string = message(new Date(), 0, "receipt");
const named: string = message({primary: "2026-05-13", value: new Date(), mode: "receipt"});
// @ts-expect-error invalid date input
message(false, 0, "receipt");
// @ts-expect-error unknown enum member
message(0, 0, "missing");
// @ts-expect-error missing source parameter
message({primary: 0, value: 0});
// @ts-expect-error unknown named argument
message({primary: 0, value: 0, mode: "receipt", extra: true});
void positional;
void named;
