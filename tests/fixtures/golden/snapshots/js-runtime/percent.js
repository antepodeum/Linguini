/** @typedef {number | bigint | string} __lgl_Numeric */

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_en(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "," + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const prefix = decimal.negative ? "-" : "";
  const suffix = "%";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_fr(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += " " + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const prefix = decimal.negative ? "-" : "";
  const suffix = " %";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_ru(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += " " + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const prefix = decimal.negative ? "-" : "";
  const suffix = " %";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_ar(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "," + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const prefix = decimal.negative ? "‎-" : "";
  const suffix = "‎%‎";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_ar_EG(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "٬" + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const localized = integer.replace(/\d/g, localizeDigit);
  const prefix = decimal.negative ? "؜-" : "";
  const suffix = "٪؜";
  return prefix + localized + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_fa(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "٬" + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const localized = integer.replace(/\d/g, __lgl_digit2);
  const prefix = decimal.negative ? "‎−" : "";
  const suffix = "٪";
  return prefix + localized + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_sv(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += " " + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const prefix = decimal.negative ? "−" : "";
  const suffix = " %";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_ee(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 5) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "," + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const prefix = decimal.negative ? "-" : "";
  const suffix = "%";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_es(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 4) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "." + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const prefix = decimal.negative ? "-" : "";
  const suffix = " %";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_tr(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "." + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const prefix = decimal.negative ? "-%" : "%";
  return prefix + integer;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_hi(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const primaryStart = integer.length - 3;
    const firstGroup = primaryStart % 2 || 2;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < primaryStart; offset += 2) {
      grouped += "," + integer.slice(offset, offset + 2);
    }
    integer = grouped + "," + integer.slice(primaryStart);
  }
  const prefix = decimal.negative ? "-" : "";
  const suffix = "%";
  return prefix + integer + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_ff_Adlm(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "⹁" + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const localized = integer.replace(/\d/g, __lgl_digit3);
  const prefix = decimal.negative ? "-" : "";
  const suffix = "%";
  return prefix + localized + suffix;
}

/**
 * @param {__lgl_Numeric} value
 * @returns {string}
 */
export function percent_ccp(value) {
  const decimal = parseGeneratedDecimal(value);
  if (!decimal) return String(value);
  let integer = scaleAndRoundBy100(decimal);
  if (integer.length > 3) {
    const firstGroup = integer.length % 3 || 3;
    let grouped = integer.slice(0, firstGroup);
    for (let offset = firstGroup; offset < integer.length; offset += 3) {
      grouped += "," + integer.slice(offset, offset + 3);
    }
    integer = grouped;
  }
  const localized = integer.replace(/\d/g, __lgl_digit4);
  const prefix = decimal.negative ? "-" : "";
  const suffix = "%";
  return prefix + localized + suffix;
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
 * @returns {string}
 */
function scaleAndRoundBy100(decimal) {
  const { integer, fraction } = decimal;
  if (integer.length + fraction.length + 2 > MAX_GENERATED_DECIMAL_DIGITS) throwInvalidNumber();
  const shifted = fraction.slice(0, 2).padEnd(2, "0");
  const scaled = integer === "0" ? String(Number(shifted)) : integer + shifted;
  if (fraction.length <= 2 || fraction[2] < "5") return scaled;
  return (BigInt(scaled) + 1n).toString();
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
function localizeDigit(digit) {
  return "٠١٢٣٤٥٦٧٨٩"[digit.charCodeAt(0) - 48];
}
