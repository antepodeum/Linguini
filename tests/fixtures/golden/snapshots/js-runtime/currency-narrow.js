/** @typedef {number | bigint | string} __lgl_Numeric */

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function formatCurrency_code_CAD_display_narrowSymbol(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo2FractionDigits(decimal);
  let integer = rounded.integer;
  const fraction = rounded.fraction.padEnd(2, "0");
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += " " + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const formatted = integer + "," + fraction;
  const prefix = decimal.negative ? "-" : "";
  const suffix = " $";
  return prefix + formatted + suffix;
}

export { formatCurrency_code_CAD_display_narrowSymbol as formatCurrency_code_USD_display_narrowSymbol };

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
function roundTo2FractionDigits(decimal) {
  if (decimal.fraction.length <= 2) return decimal;
  const fraction = decimal.fraction.slice(0, 2);
  if (decimal.fraction[2] < "5") return { integer: decimal.integer, fraction };
  const digits = (BigInt(`${decimal.integer}${fraction}`) + 1n).toString().padStart(3, "0");
  return { integer: digits.slice(0, -2), fraction: digits.slice(-2) };
}

/** @returns {never} */
function throwInvalidNumber() {
  throw new RangeError("Linguini: invalid numeric value");
}
