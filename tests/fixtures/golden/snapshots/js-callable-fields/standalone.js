import { namedMessageArgs } from "./shared.js";

/** @typedef {import("./shared.js").Item} Item */
/**
 * @param {number | bigint | string} value
 * @returns {string}
 */
function pluralEn(value) {
  if (value === "zero" || value === "one" || value === "two" || value === "few" || value === "many" || value === "other") return value;
  if (typeof value === "number" && !Number.isFinite(value)) throwInvalidPluralNumber();
  const source = String(value).trim();
  // Canonical CLDR input uses lowercase c for a non-negative compact-decimal
  // exponent. Native numbers may stringify with JavaScript's signed e/E
  // scientific notation; that notation describes only their numeric value and
  // must not set the CLDR c/e operands.
  const match = typeof value === "number"
    ? /^([+-]?)(\d+)(?:\.(\d*))?(?:[eE]([+-]?\d+))?$/.exec(source)
    : /^([+-]?)(\d+)(?:\.(\d*))?(?:c(\d+))?$/.exec(source);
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

  const digits = `${whole}${sourceFraction}`;
  const integer = decimalPosition <= 0 ? "0"
    : decimalPosition >= digitCount ? `${digits}${"0".repeat(decimalPosition - digitCount)}`
    : digits.slice(0, decimalPosition);
  const integerValue = BigInt(integer);
  const visibleFractionDigits = Math.max(0, digitCount - decimalPosition);
  if (integerValue === 1n && visibleFractionDigits === 0) return "one";
  return "other";
}

const MAX_PLURAL_DECIMAL_DIGITS = 8192;

/** @returns {never} */
function throwInvalidPluralNumber() {
  throw new RangeError("Linguini: invalid plural numeric value");
}
const marker = "Name";
const __lgl_form_Item = {
  entry: /** @type {<T extends object, U>(target: T, properties: { [K in keyof U]: { value: U[K]; writable: true; enumerable: true; configurable: true } }) => T & U} */ (Object.defineProperties)(/** @type {(value: number | bigint | string) => string} */ ((value) => {
    if (pluralEn(value) === "one") return "One";
    return "Many";
  }), {
    name: { value: Echo(marker), writable: true, enumerable: true, configurable: true },
    length: { value: /** @type {const} */ ("Length"), writable: true, enumerable: true, configurable: true },
    caller: { value: /** @type {const} */ ("Caller"), writable: true, enumerable: true, configurable: true },
    "arguments": { value: /** @type {const} */ ("Arguments"), writable: true, enumerable: true, configurable: true },
    ["__proto__"]: { value: /** @type {const} */ ("Proto"), writable: true, enumerable: true, configurable: true },
    label: { value: /** @type {const} */ ("Label"), writable: true, enumerable: true, configurable: true },
  }),
};
/**
 * @param {string} payload
 * @returns {string}
 */
function Echo(payload) {
  return String(payload);
}
const __lgl_keys_root = ["item", "count"];
/**
 * @overload
 * @param {Item} item
 * @param {number | bigint | string} count
 * @returns {string}
 */
/**
 * @overload
 * @param {{ item: Item; count: number | bigint | string }} args
 * @returns {string}
 */
/** @returns {string} */
export function message() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_root);
  const item = /** @type {Item} */ (__lgl_named_args ? __lgl_named_args.item : arguments[0]);
  const count = /** @type {number | bigint | string} */ (__lgl_named_args ? __lgl_named_args.count : arguments[1]);
  return __lgl_form_Item[item](count) + "|" + String(__lgl_form_Item[item].name) + "|" + String(__lgl_form_Item[item].length) + "|" + String(__lgl_form_Item[item].caller) + "|" + String(__lgl_form_Item[item]["arguments"]) + "|" + String(__lgl_form_Item[item].__proto__) + "|" + String(__lgl_form_Item[item].label);
}
//# sourceMappingURL=standalone.js.map
