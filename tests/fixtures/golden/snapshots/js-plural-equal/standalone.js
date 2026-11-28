import { namedMessageArgs } from "./shared.js";

/** @typedef {import("./shared.js").Item} Item */
/** @typedef {import("./shared.js").Choice} Choice */
/**
 * @param {number | bigint | string} value
 * @returns {string}
 */
function pluralRu(value) {
  if (Number.isFinite(value)) return "other";
  if (value === "zero" || value === "one" || value === "two" || value === "few" || value === "many" || value === "other") return value;
  if (typeof value === "number") throwInvalidPluralNumber();
  const source = String(value).trim();
  const match = /^([+-]?)(\d+)(?:\.(\d*))?(?:c(\d+))?$/.exec(source);
  if (!match) throwInvalidPluralNumber();

  const whole = match[2];
  const sourceFraction = match[3] ?? "";
  const exponent = Number(match[4] ?? "0");
  if (
    !Number.isSafeInteger(exponent) ||
    Math.abs(exponent) > MAX_PLURAL_DECIMAL_DIGITS ||
    (match[4]?.length ?? 0) > MAX_PLURAL_DECIMAL_DIGITS ||
    whole.length + sourceFraction.length > MAX_PLURAL_DECIMAL_DIGITS
  ) {
    throwInvalidPluralNumber();
  }

  const digitCount = whole.length + sourceFraction.length;
  const decimalPosition = whole.length + exponent;
  const expandedLength = decimalPosition <= 0
    ? -decimalPosition + digitCount
    : Math.max(decimalPosition, digitCount);
  if (expandedLength > MAX_PLURAL_DECIMAL_DIGITS) throwInvalidPluralNumber();

  return "other";
}

const MAX_PLURAL_DECIMAL_DIGITS = 8192;

/** @returns {never} */
function throwInvalidPluralNumber() {
  throw new RangeError("Linguini: invalid plural numeric value");
}
const __lgl_form_Item = {
  entry: {
    label: /** @type {(value: number | bigint | string) => string} */ ((value) => {
      pluralRu(value);
      return "Item";
    }),
  },
};
/**
 * @param {number | bigint | string} plural
 * @returns {string}
 */
function Label(plural) {
  pluralRu(plural);
  return "Stable";
}
/**
 * @param {number | bigint | string} plural
 * @param {Choice} choice
 * @returns {string}
 */
function Nested(plural, choice) {
  pluralRu(plural);
  String(choice);
  return "Nested";
}
const __lgl_keys_root = ["value", "item", "choice"];
/**
 * @overload
 * @param {number | bigint | string} value
 * @param {Item} item
 * @param {Choice} choice
 * @returns {string}
 */
/**
 * @overload
 * @param {{ value: number | bigint | string; item: Item; choice: Choice }} args
 * @returns {string}
 */
/** @returns {string} */
export function message() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_root);
  const value = /** @type {number | bigint | string} */ (__lgl_named_args ? __lgl_named_args.value : arguments[0]);
  const item = /** @type {Item} */ (__lgl_named_args ? __lgl_named_args.item : arguments[1]);
  const choice = /** @type {Choice} */ (__lgl_named_args ? __lgl_named_args.choice : arguments[2]);
  return Label(value) + "|" + Nested(value, choice) + "|" + __lgl_form_Item[item].label(value);
}
//# sourceMappingURL=standalone.js.map
