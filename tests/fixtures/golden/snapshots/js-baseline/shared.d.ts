export type Fruit = "apple" | "pear" | "orange";

export type Size = "small" | "big";

export type Money = number | bigint | string;

export type ShortDate = globalThis.Date | number | string;

export declare function normalizeMessageArgs(
  values: unknown[],
  keys: readonly string[],
): unknown[];

export declare function normalizeMessageArgs(
  values: readonly unknown[],
  keys: readonly string[],
): readonly unknown[];

export declare function namedMessageArgs(
  length: number,
  candidate: unknown,
  keys: readonly string[],
): { [key: string]: unknown } | undefined;
