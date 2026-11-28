import {message} from "./standalone.js";

const positional: string = message("entry", 1);
const named: string = message({item: "entry", count: 2n});
// @ts-expect-error unknown source enum member
message("missing", 1);
// @ts-expect-error invalid plural input
message("entry", false);
// @ts-expect-error unknown named argument
message({item: "entry", count: 1, extra: true});
// @ts-expect-error source enum remains finite
message({item: "missing", count: 1});
void positional;
void named;
