import { account } from "./en-US/account.js";
import { namedMessageArgs } from "../shared.js";

export { account };

const __lgl_keys_root = ["name"];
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
export function root() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_root);
  const name = /** @type {string} */ (__lgl_named_args ? __lgl_named_args.name : arguments[0]);
  return "Howdy " + String(name);
}

const lgl = {
  root,
  account,
};

export default lgl;
//# sourceMappingURL=en-US.js.map
