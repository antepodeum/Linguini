import { namedMessageArgs } from "./shared.js";

/** @typedef {import("./shared.js").Mode} Mode */
/** @typedef {import("./shared.js").Cash} Cash */
/** @typedef {import("./shared.js").Amount} Amount */
/** @typedef {number | bigint | string} __lgl_Numeric */

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
function formatCurrency_accounting_true_code_CHF_display_code_usage_cash(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo2FractionDigitsIncrement5(decimal);
  let integer = rounded.integer;
  const fraction = rounded.fraction;
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "," + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const formatted = integer + "." + fraction;
  const prefix = decimal.negative ? "(CHF " : "CHF ";
  const suffix = decimal.negative ? ")" : "";
  return prefix + formatted + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
function formatCurrency_accounting_true_code_DKK_display_code_usage_cash(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo2FractionDigitsIncrement50(decimal);
  let integer = rounded.integer;
  const fraction = rounded.fraction;
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "," + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const formatted = integer + "." + fraction;
  const prefix = decimal.negative ? "(DKK " : "DKK ";
  const suffix = decimal.negative ? ")" : "";
  return prefix + formatted + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
function formatCurrency_code_USD(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  const rounded = roundTo2FractionDigits(decimal);
  let integer = rounded.integer;
  const fraction = rounded.fraction.padEnd(2, "0");
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "," + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const formatted = integer + "." + fraction;
  const prefix = decimal.negative ? "-$" : "$";
  return prefix + formatted;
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
  if (!match || (match[2] === "" && (match[3] ?? "") === "")) throwInvalidNumber();

  const whole = match[2];
  const fractional = match[3] ?? "";
  const exponent = Number(match[4] ?? "0");
  if (
    !Number.isSafeInteger(exponent) ||
    Math.abs(exponent) > MAX_GENERATED_DECIMAL_DIGITS ||
    (match[4]?.length ?? 0) > MAX_GENERATED_DECIMAL_DIGITS ||
    whole.length + fractional.length > MAX_GENERATED_DECIMAL_DIGITS
  ) {
    throwInvalidNumber();
  }

  const digits = `${whole}${fractional}` || "0";
  const decimalPosition = whole.length + exponent;
  const expandedLength = decimalPosition <= 0
    ? -decimalPosition + digits.length
    : Math.max(decimalPosition, digits.length);
  if (expandedLength > MAX_GENERATED_DECIMAL_DIGITS) throwInvalidNumber();

  /** @type {string} */
  let integer;
  /** @type {string} */
  let fraction;
  if (decimalPosition <= 0) {
    integer = "0";
    fraction = `${"0".repeat(-decimalPosition)}${digits}`;
  } else if (decimalPosition >= digits.length) {
    integer = `${digits}${"0".repeat(decimalPosition - digits.length)}`;
    fraction = "";
  } else {
    integer = digits.slice(0, decimalPosition);
    fraction = digits.slice(decimalPosition);
  }
  integer = integer.replace(/^0+(?=\d)/, "");
  fraction = fraction.replace(/0+$/, "");
  return {
    negative: match[1] === "-",
    integer,
    fraction,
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

/**
 * @param {__lgl_Decimal} decimal
 * @returns {{ integer: string, fraction: string }}
 */
function roundTo2FractionDigitsIncrement5(decimal) {
  const fraction = decimal.fraction.slice(0, 2).padEnd(2, "0");
  const scaled = BigInt(`${decimal.integer}${fraction}`);
  const remainder = scaled % 5n;
  const roundUp = remainder > 2n || (remainder === 2n && decimal.fraction[2] >= "5");
  const digits = (scaled - remainder + (roundUp ? 5n : 0n)).toString().padStart(3, "0");
  return { integer: digits.slice(0, -2), fraction: digits.slice(-2) };
}

/**
 * @param {__lgl_Decimal} decimal
 * @returns {{ integer: string, fraction: string }}
 */
function roundTo2FractionDigitsIncrement50(decimal) {
  const fraction = decimal.fraction.slice(0, 2).padEnd(2, "0");
  const scaled = BigInt(`${decimal.integer}${fraction}`);
  const remainder = scaled % 50n;
  const roundUp = remainder >= 25n;
  const digits = (scaled - remainder + (roundUp ? 50n : 0n)).toString().padStart(3, "0");
  return { integer: digits.slice(0, -2), fraction: digits.slice(-2) };
}

/** @returns {never} */
function throwInvalidNumber() {
  throw new RangeError("Linguini: invalid numeric value");
}
const __lgl_form_Mode = {
  receipt: {
    label: /** @type {(value: number | bigint | string) => string} */ ((value) => {
      String(value);
      return formatCurrency_accounting_true_code_DKK_display_code_usage_cash(value);
    }),
  },
};
/**
 * @param {string} value
 * @returns {string}
 */
function Echo(value) {
  return String(value);
}
const __lgl_keys_root = ["value", "amount", "mode"];
/**
 * @overload
 * @param {Amount} value
 * @param {number | bigint | string} amount
 * @param {Mode} mode
 * @returns {string}
 */
/**
 * @overload
 * @param {{ value: Amount; amount: number | bigint | string; mode: Mode }} args
 * @returns {string}
 */
/** @returns {string} */
export function message() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_root);
  const value = /** @type {Amount} */ (__lgl_named_args ? __lgl_named_args.value : arguments[0]);
  const amount = /** @type {number | bigint | string} */ (__lgl_named_args ? __lgl_named_args.amount : arguments[1]);
  const mode = /** @type {Mode} */ (__lgl_named_args ? __lgl_named_args.mode : arguments[2]);
  return formatCurrency_accounting_true_code_CHF_display_code_usage_cash(value) + "|" + Echo(formatCurrency_accounting_true_code_CHF_display_code_usage_cash(amount)) + "|" + __lgl_form_Mode[mode].label(amount) + "|" + formatCurrency_code_USD(amount) + "|" + formatCurrency_code_USD(amount);
}
//# sourceMappingURL=standalone.js.map
