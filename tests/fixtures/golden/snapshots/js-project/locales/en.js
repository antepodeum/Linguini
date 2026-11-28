import { namedMessageArgs } from "../shared.js";

const __lgl_keys_hello = ["name"];
/**
 * @overload
 * @param {string} name
 * @returns {string}
 */
/**
 * @overload
 * @param {{ name: string }} args
 * @returns {string}
 */
/** @returns {string} */
export function hello() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_hello);
  const name = /** @type {string} */ (__lgl_named_args ? __lgl_named_args.name : arguments[0]);
  return "Hello " + String(name);
}

const lgl = {
  hello,
};

export default lgl;
//# sourceMappingURL=en.js.map
