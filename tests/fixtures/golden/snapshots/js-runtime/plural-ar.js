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
  const integer = decimalPosition <= 0 ? "0"
    : decimalPosition >= digitCount ? `${digits}${"0".repeat(decimalPosition - digitCount)}`
    : digits.slice(0, decimalPosition);
  const integerValue = BigInt(integer);
  const hasFraction = decimalPosition < digitCount && /[1-9]/.test(digits.slice(Math.max(0, decimalPosition)));
  if ((!hasFraction && (integerValue === 0n))) return "zero";
  if ((!hasFraction && (integerValue === 1n))) return "one";
  if ((!hasFraction && (integerValue === 2n))) return "two";
  const integerValueModulo100 = integerValue % 100n;
  if ((!hasFraction && ((integerValueModulo100 >= 3n && integerValueModulo100 <= 10n)))) return "few";
  if ((!hasFraction && ((integerValueModulo100 >= 11n && integerValueModulo100 <= 99n)))) return "many";
  return "other";
}

const MAX_PLURAL_DECIMAL_DIGITS = 8192;

/** @returns {never} */
function throwInvalidPluralNumber() {
  throw new RangeError("Linguini: invalid plural numeric value");
}
