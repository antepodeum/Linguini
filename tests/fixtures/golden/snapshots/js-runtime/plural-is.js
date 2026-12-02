/**
 * @param {number | bigint | string} value
 * @returns {string}
 */
export function classify(value) {
  if (value === "zero" || value === "one" || value === "two" || value === "few" || value === "many" || value === "other") return value;
  if (typeof value === "number" && !Number.isFinite(value)) throwInvalidPluralNumber();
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

  const digits = `${whole}${sourceFraction}`;
  const integerTail = decimalPosition <= 0 || decimalPosition - digitCount >= 2 ? 0
    : Number(digits.slice(Math.max(0, decimalPosition - 2), decimalPosition)
      + (decimalPosition > digitCount ? "0".repeat(decimalPosition - digitCount) : ""));
  const fraction = decimalPosition <= 0 ? `${"0".repeat(-decimalPosition)}${digits}`
    : decimalPosition >= digitCount ? "" : digits.slice(decimalPosition);
  const trimmedFraction = fraction.replace(/0+$/, "");
  const significantFractionDigits = trimmedFraction.length;
  const significantFractionValue = Number(trimmedFraction.slice(-2));
  const integerTailModulo10 = integerTail % 10;
  const significantFractionValueModulo10 = significantFractionValue % 10;
  if (significantFractionDigits === 0 && integerTailModulo10 === 1 && integerTail !== 11 || significantFractionValueModulo10 === 1 && significantFractionValue !== 11) return "one";
  return "other";
}

const MAX_PLURAL_DECIMAL_DIGITS = 8192;

/** @returns {never} */
function throwInvalidPluralNumber() {
  throw new RangeError("Linguini: invalid plural numeric value");
}
