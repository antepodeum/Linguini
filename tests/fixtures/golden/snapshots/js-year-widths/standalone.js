import { namedMessageArgs } from "./shared.js";

/** @typedef {import("./shared.js").Mode} Mode */
/** @typedef {import("./shared.js").Stamp} Stamp */
/** @typedef {import("./shared.js").Alias} Alias */
const formatDate_skeleton_yyMMM_months_3 = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_skeleton_yyMMM(value) {
  const date = coerceDate(value);
  let year = date.getUTCFullYear();
  if (year <= 0) year = 1 - year;
  return formatDate_skeleton_yyMMM_months_3[date.getUTCMonth()] + " " + padNumber(year % 100, 2);
}

/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_skeleton_yyyyMd(value) {
  const date = coerceDate(value);
  let year = date.getUTCFullYear();
  if (year <= 0) year = 1 - year;
  return String(date.getUTCMonth() + 1) + "/" + String(date.getUTCDate()) + "/" + padNumber(year, 4);
}

const formatDate_skeleton_yyyyyyQQQQ_quarters_4 = ["1st quarter", "2nd quarter", "3rd quarter", "4th quarter"];
/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_skeleton_yyyyyyQQQQ(value) {
  const date = coerceDate(value);
  let year = date.getUTCFullYear();
  if (year <= 0) year = 1 - year;
  return formatDate_skeleton_yyyyyyQQQQ_quarters_4[Math.floor(date.getUTCMonth() / 3)] + " " + padNumber(year, 6);
}

/**
 * @param {number} value
 * @param {number} length
 * @returns {string}
 */
function padNumber(value, length) {
  return String(value).padStart(length, "0");
}

/**
 * @param {globalThis.Date | number | string} value
 * @returns {globalThis.Date}
 */
function coerceDate(value) {
  /** @type {globalThis.Date} */
  let date;
  if (value instanceof Date) {
    date = value;
  } else if (typeof value === "string") {
    const fields = /^(?!-000000)(\d{4}|[+-]\d{6})-(\d{2})-(\d{2})(?:T\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(Z|[+-]\d{2}:\d{2})?)?$/.exec(value);
    if (!fields) throwInvalidDate();
    const year = Number(fields[1]);
    const month = Number(fields[2]);
    const day = Number(fields[3]);
    validateDateFields(year, month, day);
    if (value.length === fields[1].length + 6) {
      date = new Date(0);
      date.setUTCFullYear(year, month - 1, day);
    } else {
      date = new Date(fields[4] ? value : `${value}Z`);
    }
  } else {
    date = new Date(value);
  }
  if (!Number.isFinite(date.getTime())) {
    throwInvalidDate();
  }
  return date;
}

/**
 * @param {number} year
 * @param {number} month
 * @param {number} day
 * @returns {void}
 */
function validateDateFields(year, month, day) {
  const days = month === 2
    ? (year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0) ? 29 : 28)
    : (month === 4 || month === 6 || month === 9 || month === 11 ? 30 : 31);
  if (
    month < 1 || month > 12 || day < 1 || day > days
  ) {
    throwInvalidDate();
  }
}

/** @returns {never} */
function throwInvalidDate() {
  throw new RangeError("Linguini: invalid date value");
}
const __lgl_form_Mode = {
  receipt: {
    label: /** @type {(value: globalThis.Date | number | string) => string} */ ((value) => {
      String(value);
      return formatDate_skeleton_yyyyyyQQQQ(value);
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
const __lgl_keys_root = ["primary", "value", "mode"];
/**
 * @overload
 * @param {Alias} primary
 * @param {globalThis.Date | number | string} value
 * @param {Mode} mode
 * @returns {string}
 */
/**
 * @overload
 * @param {{ primary: Alias; value: globalThis.Date | number | string; mode: Mode }} args
 * @returns {string}
 */
/** @returns {string} */
export function message() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_root);
  const primary = /** @type {Alias} */ (__lgl_named_args ? __lgl_named_args.primary : arguments[0]);
  const value = /** @type {globalThis.Date | number | string} */ (__lgl_named_args ? __lgl_named_args.value : arguments[1]);
  const mode = /** @type {Mode} */ (__lgl_named_args ? __lgl_named_args.mode : arguments[2]);
  return formatDate_skeleton_yyyyMd(primary) + "|" + Echo(formatDate_skeleton_yyMMM(value)) + "|" + __lgl_form_Mode[mode].label(value);
}
//# sourceMappingURL=standalone.js.map
