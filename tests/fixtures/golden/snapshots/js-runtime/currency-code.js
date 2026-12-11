/** @typedef {number | bigint | string} __lgl_Numeric */

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_narrow_with_iso(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-$" : "$";
  const suffix = " USD";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_code_prefix(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-USD" : "USD";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_code_suffix(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-" : "";
  const suffix = "USD";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_quoted_then_code(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-¤¤USD" : "¤¤USD";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_symbol_then_code(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-$/USD" : "$/USD";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_code_then_symbol(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-USD/$" : "USD/$";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_negative_code(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "(USD" : "USD";
  const suffix = decimal.negative ? ")" : "";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_quoted_code(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-¤¤" : "¤¤";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_literal_prefix(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-¤" : "¤";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_symbol_prefix(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-$" : "$";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_literal_then_symbol(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-¤$" : "¤$";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_symbol_then_literal(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-$¤" : "$¤";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_literal_suffix(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-$" : "$";
  const suffix = "¤";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_mixed_suffix(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-" : "";
  const suffix = "$¤";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_repeated_slots(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-$¤$" : "$¤$";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_quoted_apostrophe(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-a'¤$" : "a'¤$";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_negative_affix(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "(¤$" : "¤$";
  const suffix = decimal.negative ? ")" : "";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function affix_literal_dollar(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo0FractionDigits(decimal);
  const integer = rounded.integer;
  const prefix = decimal.negative ? "-$&¤" : "$&¤";
  return prefix + integer;
}

/**
 * @typedef {object} __lgl_Decimal
 * @property {boolean} negative
 * @property {string} integer
 * @property {string} fraction
 */
const MAX_GENERATED_DECIMAL_DIGITS = 8192;

/**
 * @param {__lgl_Numeric} value
 * @returns {__lgl_Decimal | undefined}
 */
function parseGeneratedDecimal(value) {
  if (typeof value === "number" && !Number.isFinite(value)) return undefined;
  const source = String(value);
  if (typeof value === "bigint" || Number.isSafeInteger(value)) {
    const hasSign = source[0] === "-";
    const integer = hasSign ? source.slice(1) : source;
    if (integer.length > MAX_GENERATED_DECIMAL_DIGITS) throwInvalidNumber();
    return { negative: hasSign || (value === 0 && Object.is(value, -0)), integer, fraction: "" };
  }
  const match = /^([+-]?)(\d*)(?:\.(\d*))?(?:[eE]([+-]?\d+))?$/.exec(source);
  if (!match) throwInvalidNumber();
  let integer = match[2];
  let fraction = match[3] ?? "";
  const length = integer.length + fraction.length;
  if (!length || length > MAX_GENERATED_DECIMAL_DIGITS) throwInvalidNumber();

  const exponent = match[4];
  if (exponent) {
    if (exponent.length > MAX_GENERATED_DECIMAL_DIGITS) throwInvalidNumber();
    const position = integer.length + Number(exponent);
    const fractionLength = length - position;
    if (Math.max(position, fractionLength) > MAX_GENERATED_DECIMAL_DIGITS) throwInvalidNumber();
    const digits = integer + fraction;
    const split = Math.max(0, position);
    integer = digits.slice(0, split).padEnd(split, "0");
    fraction = digits.slice(split).padStart(fractionLength, "0");
  }
  let end = fraction.length;
  while (end && fraction[end - 1] === "0") end--;
  return {
    negative: match[1] === "-",
    integer: integer.replace(/^0+/, "") || "0",
    fraction: end === fraction.length ? fraction : fraction.slice(0, end),
  };
}

/**
 * @param {__lgl_Decimal} decimal
 * @returns {{ integer: string, fraction: string }}
 */
function roundTo0FractionDigits(decimal) {
  if (decimal.fraction.length <= 0) return decimal;
  if (decimal.fraction[0] < "5") return { integer: decimal.integer, fraction: "" };
  const digits = (BigInt(decimal.integer) + 1n).toString();
  return { integer: digits, fraction: "" };
}

/** @returns {never} */
function throwInvalidNumber() {
  throw new RangeError("Linguini: invalid numeric value");
}
