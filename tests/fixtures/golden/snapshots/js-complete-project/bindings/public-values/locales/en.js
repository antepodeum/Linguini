import { namedMessageArgs } from "../shared.js";
import { formatNumber } from "./en/_runtime.js";

/** @typedef {import("../shared.js").Choice} Choice */

const __lgl_keys_formatNumber = ["value"];
const __lgl_keys_normalizeMessageArgs = ["value"];
const __lgl_keys_namedMessageArgs = ["value"];
const __lgl_keys_message = ["value"];
const __lgl_keys_String = ["value"];
/**
 * @overload
 * @param {number | bigint | string} value
 * @returns {string}
 */
/**
 * @overload
 * @param {{ value: number | bigint | string }} args
 * @returns {string}
 */
/** @returns {string} */
function __lgl_name_$formatNumber() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_formatNumber);
  const value = /** @type {number | bigint | string} */ (__lgl_named_args ? __lgl_named_args.value : arguments[0]);
  return formatNumber(value);
}
export { __lgl_name_$formatNumber as formatNumber };

/**
 * @overload
 * @param {number | bigint | string} value
 * @returns {string}
 */
/**
 * @overload
 * @param {{ value: number | bigint | string }} args
 * @returns {string}
 */
/** @returns {string} */
function __lgl_name_$normalizeMessageArgs() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_normalizeMessageArgs);
  const value = /** @type {number | bigint | string} */ (__lgl_named_args ? __lgl_named_args.value : arguments[0]);
  return formatNumber(value);
}
export { __lgl_name_$normalizeMessageArgs as normalizeMessageArgs };

/**
 * @overload
 * @param {number | bigint | string} value
 * @returns {string}
 */
/**
 * @overload
 * @param {{ value: number | bigint | string }} args
 * @returns {string}
 */
/** @returns {string} */
function __lgl_name_$namedMessageArgs() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_namedMessageArgs);
  const value = /** @type {number | bigint | string} */ (__lgl_named_args ? __lgl_named_args.value : arguments[0]);
  return formatNumber(value);
}
export { __lgl_name_$namedMessageArgs as namedMessageArgs };

/**
 * @overload
 * @param {number | bigint | string} value
 * @returns {string}
 */
/**
 * @overload
 * @param {{ value: number | bigint | string }} args
 * @returns {string}
 */
/** @returns {string} */
export function message() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_message);
  const value = /** @type {number | bigint | string} */ (__lgl_named_args ? __lgl_named_args.value : arguments[0]);
  return formatNumber(value);
}

/**
 * @overload
 * @param {Choice} value
 * @returns {string}
 */
/**
 * @overload
 * @param {{ value: Choice }} args
 * @returns {string}
 */
/** @returns {string} */
function __lgl_name_$String() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_String);
  const value = /** @type {Choice} */ (__lgl_named_args ? __lgl_named_args.value : arguments[0]);
  return String(value);
}
export { __lgl_name_$String as String };

const __lgl_name_$lgl = "Catalog";
export { __lgl_name_$lgl as lgl };

const lgl = {
  formatNumber: __lgl_name_$formatNumber,
  normalizeMessageArgs: __lgl_name_$normalizeMessageArgs,
  namedMessageArgs: __lgl_name_$namedMessageArgs,
  message,
  String: __lgl_name_$String,
  lgl: __lgl_name_$lgl,
};

export default lgl;
