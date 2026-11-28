import { section } from "./fr/section.js";
import { namedMessageArgs } from "../shared.js";

export { section };

const __lgl_keys_hello = ["name"];
/**
 * Greeting
 *
 * @overload
 * @param {string} name
 * @returns {string}
 */
/**
 * Greeting
 *
 * @overload
 * @param {{ name: string }} args
 * @returns {string}
 */
/** @returns {string} */
export function hello() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_hello);
  const name = /** @type {string} */ (__lgl_named_args ? __lgl_named_args.name : arguments[0]);
  return "Bonjour " + String(name);
}

const lgl = {
  hello,
  section,
};

export default lgl;
//# sourceMappingURL=fr.js.map
