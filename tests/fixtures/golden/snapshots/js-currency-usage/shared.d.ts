export type Mode = "receipt";

export type Cash = number | bigint | string;

export type Amount = Cash;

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
