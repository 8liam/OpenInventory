import type { DomNode } from "./shots.types.ts";

/** One element per line, so git and the compare tool can both diff by line. */
export function domText(nodes: readonly DomNode[]): string {
  return `[\n${nodes.map((node) => JSON.stringify(node)).join(",\n")}\n]\n`;
}
