const formatDate_skeleton_yMMM_standalone_months_3 = ["Faoi", "Gearr", "Màrt", "Gibl", "Cèit", "Ògmh", "Iuch", "Lùna", "Sult", "Dàmh", "Samh", "Dùbh"];
/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
export function formatDate_skeleton_yMMM(value) {
  const date = coerceDate(value);
  const extendedYear = date.getUTCFullYear();
  const month = date.getUTCMonth();
  const weekYear = getWeekYear(date, extendedYear, month);
  return formatDate_skeleton_yMMM_standalone_months_3[month] + " " + String(weekYear);
}

/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
export function formatDate_calendar_iso8601_skeleton_yMMM(value) {
  const date = coerceDate(value);
  const extendedYear = date.getUTCFullYear();
  const month = date.getUTCMonth();
  const weekYear = getWeekYearSunday4Days(date, extendedYear, month);
  return formatDate_skeleton_yMMM_standalone_months_3[month] + " " + String(weekYear);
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
/**
 * @param {globalThis.Date} date
 * @param {number} year
 * @param {number} month
 * @returns {number}
 */
function getWeekYear(date, year, month) {
  if (month === 11) {
    const day = date.getUTCDate();
    if (day >= 26 && day + 6 - date.getUTCDay() > 31) return year + 1;
  }
  return year;
}
/**
 * @param {globalThis.Date} date
 * @param {number} year
 * @param {number} month
 * @returns {number}
 */
function getWeekYearSunday4Days(date, year, month) {
  if (month === 0) {
    const day = date.getUTCDate();
    if (day <= 3 && day + 3 - date.getUTCDay() < 1) return year - 1;
  }
  if (month === 11) {
    const day = date.getUTCDate();
    if (day >= 29 && day + 3 - date.getUTCDay() > 31) return year + 1;
  }
  return year;
}
