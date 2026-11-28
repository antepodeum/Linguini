import { namedMessageArgs } from "./shared.js";

/** @typedef {import("./shared.js").__lgl_type_any} __lgl_type_any */
/** @typedef {import("./shared.js").__lgl_type_unknown} __lgl_type_unknown */
/** @typedef {import("./shared.js").__lgl_type_never} __lgl_type_never */
/** @typedef {import("./shared.js").__lgl_type_number} __lgl_type_number */
/** @typedef {import("./shared.js").__lgl_type_bigint} __lgl_type_bigint */
/** @typedef {import("./shared.js").__lgl_type_boolean} __lgl_type_boolean */
/** @typedef {import("./shared.js").__lgl_type_string} __lgl_type_string */
/** @typedef {import("./shared.js").__lgl_name_scoped$symbol} __lgl_name_scoped$symbol */
/** @typedef {import("./shared.js").__lgl_type_object} __lgl_type_object */
/** @typedef {import("./shared.js").__lgl_type_undefined} __lgl_type_undefined */
/** @typedef {import("./shared.js").__lgl_type_keyof} __lgl_type_keyof */
/** @typedef {import("./shared.js").__lgl_type_unique} __lgl_type_unique */
/** @typedef {import("./shared.js").__lgl_type_readonly} __lgl_type_readonly */
/** @typedef {import("./shared.js").__lgl_type_infer} __lgl_type_infer */
/** @typedef {import("./shared.js").__lgl_type_as} __lgl_type_as */
/** @typedef {import("./shared.js").__lgl_name_766F6964} __lgl_name_766F6964 */
/** @typedef {import("./shared.js").intrinsic} intrinsic */
/** @typedef {import("./shared.js").type} type */
/** @typedef {import("./shared.js").abstract} abstract */
/** @typedef {import("./shared.js").constructor} constructor */
/** @typedef {import("./shared.js").__lgl_name_5F5F6C676C5F747970655F737472696E67} __lgl_name_5F5F6C676C5F747970655F737472696E67 */
/**
 * @param {__lgl_type_any} string
 * @param {__lgl_type_unknown} number
 * @param {__lgl_type_never} arg_never
 * @param {__lgl_type_number} arg_number
 * @param {__lgl_type_bigint} arg_bigint
 * @param {__lgl_type_boolean} arg_boolean
 * @param {__lgl_type_string} arg_string
 * @param {__lgl_name_scoped$symbol} arg_symbol
 * @param {__lgl_type_object} arg_object
 * @param {__lgl_type_undefined} arg_undefined
 * @param {__lgl_type_keyof} arg_keyof
 * @param {__lgl_type_unique} arg_unique
 * @param {__lgl_type_readonly} arg_readonly
 * @param {__lgl_type_infer} arg_infer
 * @param {__lgl_type_as} arg_as
 * @param {__lgl_name_766F6964} arg_void
 * @param {intrinsic} arg_intrinsic
 * @param {type} arg_type
 * @param {abstract} arg_abstract
 * @param {constructor} arg_constructor
 * @param {__lgl_name_5F5F6C676C5F747970655F737472696E67} arg_custom
 * @returns {string}
 */
function Forward(string, number, arg_never, arg_number, arg_bigint, arg_boolean, arg_string, arg_symbol, arg_object, arg_undefined, arg_keyof, arg_unique, arg_readonly, arg_infer, arg_as, arg_void, arg_intrinsic, arg_type, arg_abstract, arg_constructor, arg_custom) {
  return String(string) + "|" + String(number) + "|" + String(arg_never) + "|" + String(arg_number) + "|" + String(arg_bigint) + "|" + String(arg_boolean) + "|" + String(arg_string) + "|" + String(arg_symbol) + "|" + String(arg_object) + "|" + String(arg_undefined) + "|" + String(arg_keyof) + "|" + String(arg_unique) + "|" + String(arg_readonly) + "|" + String(arg_infer) + "|" + String(arg_as) + "|" + String(arg_void) + "|" + String(arg_intrinsic) + "|" + String(arg_type) + "|" + String(arg_abstract) + "|" + String(arg_constructor) + "|" + String(arg_custom);
}
const __lgl_keys_root = ["string", "number", "arg_never", "arg_number", "arg_bigint", "arg_boolean", "arg_string", "arg_symbol", "arg_object", "arg_undefined", "arg_keyof", "arg_unique", "arg_readonly", "arg_infer", "arg_as", "arg_void", "arg_intrinsic", "arg_type", "arg_abstract", "arg_constructor", "arg_custom"];
/**
 * @overload
 * @param {__lgl_type_any} string
 * @param {__lgl_type_unknown} number
 * @param {__lgl_type_never} arg_never
 * @param {__lgl_type_number} arg_number
 * @param {__lgl_type_bigint} arg_bigint
 * @param {__lgl_type_boolean} arg_boolean
 * @param {__lgl_type_string} arg_string
 * @param {__lgl_name_scoped$symbol} arg_symbol
 * @param {__lgl_type_object} arg_object
 * @param {__lgl_type_undefined} arg_undefined
 * @param {__lgl_type_keyof} arg_keyof
 * @param {__lgl_type_unique} arg_unique
 * @param {__lgl_type_readonly} arg_readonly
 * @param {__lgl_type_infer} arg_infer
 * @param {__lgl_type_as} arg_as
 * @param {__lgl_name_766F6964} arg_void
 * @param {intrinsic} arg_intrinsic
 * @param {type} arg_type
 * @param {abstract} arg_abstract
 * @param {constructor} arg_constructor
 * @param {__lgl_name_5F5F6C676C5F747970655F737472696E67} arg_custom
 * @returns {string}
 */
/**
 * @overload
 * @param {{ string: __lgl_type_any; number: __lgl_type_unknown; arg_never: __lgl_type_never; arg_number: __lgl_type_number; arg_bigint: __lgl_type_bigint; arg_boolean: __lgl_type_boolean; arg_string: __lgl_type_string; arg_symbol: __lgl_name_scoped$symbol; arg_object: __lgl_type_object; arg_undefined: __lgl_type_undefined; arg_keyof: __lgl_type_keyof; arg_unique: __lgl_type_unique; arg_readonly: __lgl_type_readonly; arg_infer: __lgl_type_infer; arg_as: __lgl_type_as; arg_void: __lgl_name_766F6964; arg_intrinsic: intrinsic; arg_type: type; arg_abstract: abstract; arg_constructor: constructor; arg_custom: __lgl_name_5F5F6C676C5F747970655F737472696E67 }} args
 * @returns {string}
 */
/** @returns {string} */
export function message() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_root);
  const string = /** @type {__lgl_type_any} */ (__lgl_named_args ? __lgl_named_args.string : arguments[0]);
  const number = /** @type {__lgl_type_unknown} */ (__lgl_named_args ? __lgl_named_args.number : arguments[1]);
  const arg_never = /** @type {__lgl_type_never} */ (__lgl_named_args ? __lgl_named_args.arg_never : arguments[2]);
  const arg_number = /** @type {__lgl_type_number} */ (__lgl_named_args ? __lgl_named_args.arg_number : arguments[3]);
  const arg_bigint = /** @type {__lgl_type_bigint} */ (__lgl_named_args ? __lgl_named_args.arg_bigint : arguments[4]);
  const arg_boolean = /** @type {__lgl_type_boolean} */ (__lgl_named_args ? __lgl_named_args.arg_boolean : arguments[5]);
  const arg_string = /** @type {__lgl_type_string} */ (__lgl_named_args ? __lgl_named_args.arg_string : arguments[6]);
  const arg_symbol = /** @type {__lgl_name_scoped$symbol} */ (__lgl_named_args ? __lgl_named_args.arg_symbol : arguments[7]);
  const arg_object = /** @type {__lgl_type_object} */ (__lgl_named_args ? __lgl_named_args.arg_object : arguments[8]);
  const arg_undefined = /** @type {__lgl_type_undefined} */ (__lgl_named_args ? __lgl_named_args.arg_undefined : arguments[9]);
  const arg_keyof = /** @type {__lgl_type_keyof} */ (__lgl_named_args ? __lgl_named_args.arg_keyof : arguments[10]);
  const arg_unique = /** @type {__lgl_type_unique} */ (__lgl_named_args ? __lgl_named_args.arg_unique : arguments[11]);
  const arg_readonly = /** @type {__lgl_type_readonly} */ (__lgl_named_args ? __lgl_named_args.arg_readonly : arguments[12]);
  const arg_infer = /** @type {__lgl_type_infer} */ (__lgl_named_args ? __lgl_named_args.arg_infer : arguments[13]);
  const arg_as = /** @type {__lgl_type_as} */ (__lgl_named_args ? __lgl_named_args.arg_as : arguments[14]);
  const arg_void = /** @type {__lgl_name_766F6964} */ (__lgl_named_args ? __lgl_named_args.arg_void : arguments[15]);
  const arg_intrinsic = /** @type {intrinsic} */ (__lgl_named_args ? __lgl_named_args.arg_intrinsic : arguments[16]);
  const arg_type = /** @type {type} */ (__lgl_named_args ? __lgl_named_args.arg_type : arguments[17]);
  const arg_abstract = /** @type {abstract} */ (__lgl_named_args ? __lgl_named_args.arg_abstract : arguments[18]);
  const arg_constructor = /** @type {constructor} */ (__lgl_named_args ? __lgl_named_args.arg_constructor : arguments[19]);
  const arg_custom = /** @type {__lgl_name_5F5F6C676C5F747970655F737472696E67} */ (__lgl_named_args ? __lgl_named_args.arg_custom : arguments[20]);
  return Forward(string, number, arg_never, arg_number, arg_bigint, arg_boolean, arg_string, arg_symbol, arg_object, arg_undefined, arg_keyof, arg_unique, arg_readonly, arg_infer, arg_as, arg_void, arg_intrinsic, arg_type, arg_abstract, arg_constructor, arg_custom);
}
//# sourceMappingURL=standalone.js.map
