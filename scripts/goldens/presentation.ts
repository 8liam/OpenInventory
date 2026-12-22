/**
 * Records what the TypeScript copy, themes, `cn` and formatters return, for the Rust port in
 * `crates/core` to match: `node scripts/goldens/presentation.ts`.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { cnGolden } from "./cn-cases.ts";
import { copyGolden } from "./copy-cases.ts";
import { formatGolden } from "./format-cases.ts";
import { themeGolden } from "./theme-cases.ts";

const OUTPUT_DIR = new URL("../../fixtures/golden/", import.meta.url);

/** One entry of each top-level list or table per line, so a changed golden diffs readably. */
function toJson(golden: Readonly<Record<string, unknown>>): string {
  const sections = Object.entries(golden).map(([name, value]) => {
    if (!Array.isArray(value) || value.length === 0) {
      return `${JSON.stringify(name)}: ${JSON.stringify(value)}`;
    }
    const rows = value.map((entry: unknown) => JSON.stringify(entry)).join(",\n");
    return `${JSON.stringify(name)}: [\n${rows}\n]`;
  });
  return `{\n${sections.join(",\n")}\n}\n`;
}

const goldens = {
  copy: copyGolden(),
  format: await formatGolden(),
  theme: themeGolden(),
  cn: cnGolden(),
};

mkdirSync(OUTPUT_DIR, { recursive: true });
for (const [name, golden] of Object.entries(goldens)) {
  writeFileSync(new URL(`${name}.json`, OUTPUT_DIR), toJson(golden));
}
