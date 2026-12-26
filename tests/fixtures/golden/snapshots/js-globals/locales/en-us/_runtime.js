/**
 * @param {number | bigint | string} value
 * @returns {string}
 */
export function pluralEnUs(value) {
  let integerValue;
  if (typeof value === "number") {
    if (!Number.isFinite(value)) throwInvalidPluralNumber();
    if (!Number.isInteger(value)) return "other";
    integerValue = Math.abs(value);
  } else {
    if (value === "zero" || value === "one" || value === "two" || value === "few" || value === "many" || value === "other") return value;
    const source = String(value).trim();
    const match = /^[+-]?(\d+)(?:\.(\d*))?(?:c(\d+))?$/.exec(source);
    if (!match) throwInvalidPluralNumber();

    const whole = match[1];
    const sourceFraction = match[2] ?? "";
    const exponentText = match[3] ?? "";
    if (exponentText.length > MAX_PLURAL_DECIMAL_DIGITS) throwInvalidPluralNumber();

    const exponent = Number(exponentText);
    const digitCount = whole.length + sourceFraction.length;
    const decimalPosition = whole.length + exponent;

    const expandedLength = Math.max(decimalPosition, digitCount);
    if (expandedLength > MAX_PLURAL_DECIMAL_DIGITS) throwInvalidPluralNumber();

    if (decimalPosition < digitCount) return "other";
    integerValue = Number((whole + sourceFraction).padEnd(decimalPosition, "0"));
  }
  if (integerValue === 1) return "one";
  return "other";
}

const MAX_PLURAL_DECIMAL_DIGITS = 8192;

/** @returns {never} */
function throwInvalidPluralNumber() {
  throw new RangeError("Linguini: invalid plural numeric value");
}
//# sourceMappingURL=_runtime.js.map
