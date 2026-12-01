import { namedMessageArgs } from "./shared.js";

/** @typedef {import("./shared.js").Mode} Mode */
/** @typedef {import("./shared.js").Stamp} Stamp */
/** @typedef {import("./shared.js").Alias} Alias */
/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_calendar_buddhist_skeleton_GyyyyMMdd(value) {
  const date = coerceDate(value);
  const year = date.getUTCFullYear() + 543;
  const yearMagnitude = Math.abs(year);
  const yearSign = year < 0 ? "-" : "";
  return padNumber(date.getUTCMonth() + 1, 2) + "/" + padNumber(date.getUTCDate(), 2) + "/" + (yearSign + padNumber(yearMagnitude, 4)) + " BE";
}

/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_calendar_buddhist_skeleton_GyyyyMMddHmsSSS(value) {
  const date = coerceDate(value);
  const year = date.getUTCFullYear() + 543;
  const yearMagnitude = Math.abs(year);
  const yearSign = year < 0 ? "-" : "";
  return padNumber(date.getUTCMonth() + 1, 2) + "/" + padNumber(date.getUTCDate(), 2) + "/" + (yearSign + padNumber(yearMagnitude, 4)) + " BE, " + padNumber(date.getUTCHours(), 2) + ":" + padNumber(date.getUTCMinutes(), 2) + ":" + padNumber(date.getUTCSeconds(), 2) + "." + padNumber(date.getUTCMilliseconds(), 3);
}

/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_calendar_roc_skeleton_Gy(value) {
  const date = coerceDate(value);
  const calendarYear = date.getUTCFullYear() - 1911;
  const year = calendarYear > 0 ? calendarYear : 1 - calendarYear;
  return String(year) + " " + (calendarYear > 0 ? "Minguo" : "B.R.O.C.");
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
      return formatDate_calendar_buddhist_skeleton_GyyyyMMddHmsSSS(value);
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
  return formatDate_calendar_buddhist_skeleton_GyyyyMMdd(primary) + "|" + Echo(formatDate_calendar_roc_skeleton_Gy(value)) + "|" + __lgl_form_Mode[mode].label(value);
}
//# sourceMappingURL=standalone.js.map
