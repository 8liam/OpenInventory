/** Golden files that diff well, and a readable difference between two JSON values. */

const LINE_WIDTH = 160;
const MAX_SHOWN = 120;

/** Two-space JSON in which any value that fits on one line stays on one line. */
export function formatJson(value: unknown): string {
  return `${layout(value, "")}\n`;
}

function layout(value: unknown, indent: string): string {
  const inline = JSON.stringify(value) ?? "null";
  if (typeof value !== "object" || value === null || indent.length + inline.length <= LINE_WIDTH)
    return inline;
  const inner = `${indent}  `;
  const lines = Array.isArray(value)
    ? value.map((item) => layout(item, inner))
    : Object.entries(value).map(([key, item]) => `${JSON.stringify(key)}: ${layout(item, inner)}`);
  const [open, close] = Array.isArray(value) ? "[]" : "{}";
  return `${open}\n${inner}${lines.join(`,\n${inner}`)}\n${indent}${close}`;
}

const show = (value: unknown) => (JSON.stringify(value) ?? "nothing").slice(0, MAX_SHOWN);
const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

/** The first `limit` places where two JSON values differ. Key order in an object is ignored. */
export function firstDifferences(expected: unknown, actual: unknown, limit: number): string[] {
  const found: string[] = [];
  const visit = (a: unknown, b: unknown, path: string): void => {
    if (found.length >= limit || Object.is(a, b)) return;
    if (!isObject(a) || !isObject(b) || Array.isArray(a) !== Array.isArray(b)) {
      found.push(`${path || "(root)"}: expected ${show(a)}, got ${show(b)}`);
      return;
    }
    for (const key of new Set([...Object.keys(a), ...Object.keys(b)]))
      visit(a[key], b[key], path ? `${path}.${key}` : key);
  };
  visit(expected, actual, "");
  return found;
}
