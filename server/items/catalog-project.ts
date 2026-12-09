import { NON_ASCII, UNICODE_ESCAPE } from "./catalog.config.ts";
import type { FieldShape } from "./catalog.types.ts";

function isRecord(value: unknown): value is Readonly<Record<string, unknown>> {
  return typeof value === "object" && value !== null;
}

/** Copies only the fields in `shape`, through arrays; absent fields stay absent. */
export function project(value: unknown, shape: FieldShape): unknown {
  if (Array.isArray(value)) return value.map((entry: unknown) => project(entry, shape));
  if (!isRecord(value)) return value;
  const kept: Record<string, unknown> = {};
  // `for in` over the record is several times faster than walking the shape, and this runs at start-up.
  for (const key in value) {
    const child = shape[key];
    if (child === undefined || !Object.hasOwn(shape, key)) continue;
    kept[key] = child === true ? value[key] : project(value[key], child);
  }
  return kept;
}

/**
 * Whether a cached record holds only whitelisted fields, so projecting its file can be skipped.
 * Nested lists are judged by their first entry, as a file is by its first record.
 */
export function isSlim(value: unknown, shape: FieldShape): boolean {
  if (Array.isArray(value)) return value.length === 0 || isSlim(value[0], shape);
  if (!isRecord(value)) return true;
  for (const key in value) {
    const child = shape[key];
    if (child === undefined || !Object.hasOwn(shape, key)) return false;
    if (child !== true && !isSlim(value[key], child)) return false;
  }
  return true;
}

/**
 * JSON with every non-ASCII character escaped. SQLite hands an ASCII row to V8 as a one-byte
 * string, which reads and parses much faster than the two-byte one a single "★" would force.
 */
export function toAsciiJson(value: unknown): string {
  return JSON.stringify(value).replace(
    NON_ASCII,
    (char) =>
      `\\u${char.charCodeAt(0).toString(UNICODE_ESCAPE.radix).padStart(UNICODE_ESCAPE.digits, "0")}`,
  );
}
