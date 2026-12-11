/** @typedef {number | bigint | string} __lgl_Numeric */

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_en(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "." + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_fr(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "," + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_ru(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "," + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_ar(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "." + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "‎-" : "") + exponentDigits;
  const prefix = decimal.negative ? "‎-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_ar_EG(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "٫" + fraction : integer;
  const localized = formatted.replace(/\d/g, localizeDigit);
  const exponentDigits = String(Math.abs(exponent));
  const scientific = localized + "أس" + (exponent < 0 ? "؜-" : "") + exponentDigits.replace(/\d/g, localizeDigit);
  const prefix = decimal.negative ? "؜-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_fa(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "٫" + fraction : integer;
  const localized = formatted.replace(/\d/g, __lgl_digit2);
  const exponentDigits = String(Math.abs(exponent));
  const scientific = localized + "×۱۰^" + (exponent < 0 ? "‎−" : "") + exponentDigits.replace(/\d/g, __lgl_digit2);
  const prefix = decimal.negative ? "‎−" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_sv(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "," + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "×10^" + (exponent < 0 ? "−" : "") + exponentDigits;
  const prefix = decimal.negative ? "−" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_ee(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "." + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_es(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "," + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_tr(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "," + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_hi(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "." + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-[" : "[";
  const suffix = "]";
  return prefix + scientific + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_ff_Adlm(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "." + fraction : integer;
  const localized = formatted.replace(/\d/g, __lgl_digit3);
  const exponentDigits = String(Math.abs(exponent));
  const scientific = localized + "𞤉" + (exponent < 0 ? "-" : "") + exponentDigits.replace(/\d/g, __lgl_digit3);
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_ccp(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "." + fraction : integer;
  const localized = formatted.replace(/\d/g, __lgl_digit4);
  const exponentDigits = String(Math.abs(exponent));
  const scientific = localized + "E" + (exponent < 0 ? "-" : "") + exponentDigits.replace(/\d/g, __lgl_digit4);
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_lo(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "," + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_si(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "." + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-" : "";
  return prefix + scientific;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_mr(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "." + fraction : integer;
  const localized = formatted.replace(/\d/g, __lgl_digit5);
  const exponentDigits = String(Math.abs(exponent));
  const scientific = localized + "E" + (exponent < 0 ? "-" : "") + exponentDigits.replace(/\d/g, __lgl_digit5);
  const prefix = decimal.negative ? "-[" : "[";
  const suffix = "]";
  return prefix + scientific + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function engineering_gu(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const mantissa = engineeringWith3IntegerDigits(decimal);
  const exponent = mantissa.exponent;
  const integer = mantissa.integer;
  const fraction = mantissa.fraction;
  const formatted = fraction ? integer + "." + fraction : integer;
  const exponentDigits = String(Math.abs(exponent));
  const scientific = formatted + "E" + (exponent < 0 ? "-" : "") + exponentDigits;
  const prefix = decimal.negative ? "-[" : "[";
  const suffix = "]";
  return prefix + scientific + suffix;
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
 * @returns {__lgl_Decimal & { exponent: number }}
 */
function engineeringWith3IntegerDigits(decimal) {
  if (decimal.integer === "0" && decimal.fraction === "") {
    return { negative: decimal.negative, integer: "0", fraction: "", exponent: 0 };
  }
  /** @type {string} */
  let source;
  /** @type {number} */
  let exponent;
  if (decimal.integer !== "0") {
    source = `${decimal.integer}${decimal.fraction}`;
    exponent = decimal.integer.length - 1;
  } else {
    const first = decimal.fraction.search(/[1-9]/);
    source = decimal.fraction.slice(first);
    exponent = -first - 1;
  }
  const integerDigits = exponent - Math.floor(exponent / 3) * 3 + 1;
  exponent -= integerDigits - 1;
  return {
    negative: decimal.negative,
    integer: source.slice(0, integerDigits).padEnd(integerDigits, "0"),
    fraction: source.slice(integerDigits).replace(/0+$/, ""),
    exponent,
  };
}

/** @returns {never} */
function throwInvalidNumber() {
  throw new RangeError("Linguini: invalid numeric value");
}
/**
 * @param {string} digit
 * @returns {string}
 */
function __lgl_digit2(digit) {
  return "۰۱۲۳۴۵۶۷۸۹"[digit.charCodeAt(0) - 48];
}
/**
 * @param {string} digit
 * @returns {string}
 */
function __lgl_digit3(digit) {
  return String.fromCodePoint(digit.charCodeAt(0) + 125216);
}
/**
 * @param {string} digit
 * @returns {string}
 */
function __lgl_digit4(digit) {
  return String.fromCodePoint(digit.charCodeAt(0) + 69894);
}
/**
 * @param {string} digit
 * @returns {string}
 */
function __lgl_digit5(digit) {
  return "०१२३४५६७८९"[digit.charCodeAt(0) - 48];
}
/**
 * @param {string} digit
 * @returns {string}
 */
function localizeDigit(digit) {
  return "٠١٢٣٤٥٦٧٨٩"[digit.charCodeAt(0) - 48];
}
