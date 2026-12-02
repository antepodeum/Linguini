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
  const visibleFractionDigits = Math.max(0, digitCount - decimalPosition);
  const fractionValue = decimalPosition >= digitCount ? 0
    : Number(digits.slice(Math.max(0, decimalPosition, digitCount - 2)));
  const hasFraction = decimalPosition < digitCount && /[1-9]/.test(digits.slice(Math.max(0, decimalPosition)));
  const integerTailModulo10 = integerTail % 10;
  if ((!hasFraction && (integerTailModulo10 === 0)) || (!hasFraction && ((integerTail >= 11 && integerTail <= 19))) || visibleFractionDigits === 2 && (fractionValue >= 11 && fractionValue <= 19)) return "zero";
  const fractionValueModulo10 = fractionValue % 10;
  if ((!hasFraction && (integerTailModulo10 === 1)) && !(!hasFraction && (integerTail === 11)) || visibleFractionDigits === 2 && fractionValueModulo10 === 1 && fractionValue !== 11 || visibleFractionDigits !== 2 && fractionValueModulo10 === 1) return "one";
  return "other";
}

const MAX_PLURAL_DECIMAL_DIGITS = 8192;

/** @returns {never} */
function throwInvalidPluralNumber() {
  throw new RangeError("Linguini: invalid plural numeric value");
}
