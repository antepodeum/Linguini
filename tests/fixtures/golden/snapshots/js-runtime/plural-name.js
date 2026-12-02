/**
 * @param {number | bigint | string} value
 * @returns {string}
 */
function __lgl_name_$String(value) {
  let integerTail;
  if (typeof value === "number" && Number.isSafeInteger(value)) {
    integerTail = Math.abs(value) % 100;
  } else {
    if (value === "zero" || value === "one" || value === "two" || value === "few" || value === "many" || value === "other") return value;
    if (typeof value === "number" && !Number.isInteger(value)) {
      if (!Number.isFinite(value)) throwInvalidPluralNumber();
      return "other";
    }
    const source = String(value).trim();
    const match = typeof value === "number"
      ? /^[+-]?(\d+)(?:\.(\d*))?(?:[eE]([+-]?\d+))?$/.exec(source)
      : /^[+-]?(\d+)(?:\.(\d*))?(?:c(\d+))?$/.exec(source);
    if (!match) throwInvalidPluralNumber();

    const whole = match[1];
    const sourceFraction = match[2] ?? "";
    const exponentText = match[3] ?? "";
    if (exponentText.length > MAX_PLURAL_DECIMAL_DIGITS) throwInvalidPluralNumber();

    const exponent = Number(exponentText);
    const digitCount = whole.length + sourceFraction.length;
    const decimalPosition = whole.length + exponent;

    const expandedLength = decimalPosition <= 0
      ? digitCount - decimalPosition
      : Math.max(decimalPosition, digitCount);
    if (expandedLength > MAX_PLURAL_DECIMAL_DIGITS) throwInvalidPluralNumber();

    const visibleFractionDigits = Math.max(0, digitCount - decimalPosition);
    if (visibleFractionDigits !== 0) return "other";
    const digits = `${whole}${sourceFraction}`;
    integerTail = decimalPosition <= 0 || decimalPosition - digitCount >= 2 ? 0
      : Number(digits.slice(Math.max(0, decimalPosition - 2), decimalPosition)
        + (decimalPosition > digitCount ? "0".repeat(decimalPosition - digitCount) : ""));
  }
  const integerTailModulo10 = integerTail % 10;
  if (integerTailModulo10 === 1 && integerTail !== 11) return "one";
  if ((integerTailModulo10 >= 2 && integerTailModulo10 <= 4) && (integerTail < 12 || integerTail > 14)) return "few";
  return "many";
}

const MAX_PLURAL_DECIMAL_DIGITS = 8192;

/** @returns {never} */
function throwInvalidPluralNumber() {
  throw new RangeError("Linguini: invalid plural numeric value");
}
export { __lgl_name_$String as String };
