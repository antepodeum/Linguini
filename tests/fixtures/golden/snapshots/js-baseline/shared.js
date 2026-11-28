/** @typedef {"apple" | "pear" | "orange"} Fruit */
/** @typedef {"small" | "big"} Size */
/** @typedef {number | bigint | string} Money */
/** @typedef {globalThis.Date | number | string} ShortDate */

/**
 * @overload
 * @param {unknown[]} values
 * @param {readonly string[]} keys
 * @returns {unknown[]}
 */
/**
 * @overload
 * @param {readonly unknown[]} values
 * @param {readonly string[]} keys
 * @returns {readonly unknown[]}
 */
/**
 * @param {readonly unknown[]} values
 * @param {readonly string[]} keys
 * @returns {readonly unknown[]}
 */
export function normalizeMessageArgs(values, keys) {
  if (values.length !== 1) return values;
  const record = namedMessageArgs(1, values[0], keys);
  return record ? keys.map((key) => record[key]) : values;
}

/**
 * @param {number} length
 * @param {unknown} candidate
 * @param {readonly string[]} keys
 * @returns {{ [key: string]: unknown } | undefined}
 */
export function namedMessageArgs(length, candidate, keys) {
  if (length !== 1) return undefined;
  if (typeof candidate !== "object" || candidate === null) {
    return undefined;
  }
  const record = /** @type { { [key: string]: unknown } } */ (candidate);
  if (!keys.every((key) => Object.prototype.hasOwnProperty.call(record, key))) {
    return undefined;
  }
  /** @type {(string | symbol)[] | undefined} */
  let unknown;
  Reflect.ownKeys(record).forEach((key) => {
    if (typeof key !== "string" || !keys.includes(key)) {
      (unknown ??= []).push(key);
    }
  });
  if (unknown) {
    throw new TypeError(
      `Linguini message arguments contain unknown keys: ${unknown.map(String).sort().join(", ")}`,
    );
  }
  return record;
}
