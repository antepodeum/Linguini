import { namedMessageArgs } from "../shared.js";
import { Forward } from "./en/_globals.js";

/** @typedef {import("../shared.js").Date} Date */
/** @typedef {import("../shared.js").globalThis} globalThis */
/** @typedef {import("../shared.js").Input} Input */

const __lgl_keys_root = ["value", "direct"];
/**
 * @overload
 * @param {Input} value
 * @param {globalThis.Date | number | string} direct
 * @returns {string}
 */
/**
 * @overload
 * @param {{ value: Input; direct: globalThis.Date | number | string }} args
 * @returns {string}
 */
/** @returns {string} */
export function root() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_root);
  const value = /** @type {Input} */ (__lgl_named_args ? __lgl_named_args.value : arguments[0]);
  const direct = /** @type {globalThis.Date | number | string} */ (__lgl_named_args ? __lgl_named_args.direct : arguments[1]);
  return Forward(value, direct);
}

const lgl = {
  root,
};

export default lgl;
