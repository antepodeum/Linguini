import { namedMessageArgs } from "./shared.js";

/** @typedef {import("./shared.js").Mode} Mode */
/** @typedef {import("./shared.js").Stamp} Stamp */
/** @typedef {import("./shared.js").Alias} Alias */
const formatDate_months_3 = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate(value) {
  const date = coerceDate(value);
  let year = date.getUTCFullYear();
  if (year <= 0) year = 1 - year;
  return formatDate_months_3[date.getUTCMonth()] + " " + String(date.getUTCDate()) + ", " + String(year);
}

/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_skeleton_yMd(value) {
  const date = coerceDate(value);
  let year = date.getUTCFullYear();
  if (year <= 0) year = 1 - year;
  return String(date.getUTCMonth() + 1) + "/" + String(date.getUTCDate()) + "/" + String(year);
}

/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_style_medium_time_style_short(value) {
  const date = coerceDate(value);
  let year = date.getUTCFullYear();
  if (year <= 0) year = 1 - year;
  return formatDate_months_3[date.getUTCMonth()] + " " + String(date.getUTCDate()) + ", " + String(year) + ", " + String(date.getUTCHours() % 12 || 12) + ":" + padNumber(date.getUTCMinutes(), 2) + " " + (date.getUTCHours() < 12 ? "AM" : "PM");
}

/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_time_style_short(value) {
  const date = coerceDate(value);
  return String(date.getUTCHours() % 12 || 12) + ":" + padNumber(date.getUTCMinutes(), 2) + " " + (date.getUTCHours() < 12 ? "AM" : "PM");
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
      return formatDate(value);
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
/**
 * @param {string} copy
 * @returns {string}
 */
function root_inline(copy) {
  return String(copy);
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
  return formatDate(primary) + "|" + formatDate(value) + "|" + formatDate(value) + "|" + Echo(formatDate(value)) + "|" + root_inline(formatDate(value)) + "|" + __lgl_form_Mode[mode].label(value) + "|" + formatDate_style_medium_time_style_short(value) + "|" + formatDate_time_style_short(value) + "|" + formatDate_skeleton_yMd(value);
}
//# sourceMappingURL=standalone.js.map
