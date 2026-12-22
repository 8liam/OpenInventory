// Records the DOM the React components render, for the Rust components to be compared with.
// Run from the repository root, with its node_modules installed:
//   node --import ./test/setup/register.ts crates/web/tools/goldens/dom.tsx
import { mkdirSync, writeFileSync } from "node:fs";
import { cleanup, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { act } from "react";
import type { GoldenCases } from "./cases.types";
import { PRIMITIVE_CASES } from "./primitives.cases";
import { SELECT_CASES } from "./select.cases";
import { TABLE_CASES } from "./data-table.cases";

const OUT = "fixtures/golden/dom";
const GROUPS: Readonly<Record<string, GoldenCases>> = {
  primitives: PRIMITIVE_CASES,
  select: SELECT_CASES,
  "data-table": TABLE_CASES,
};

mkdirSync(OUT, { recursive: true });
for (const [group, cases] of Object.entries(GROUPS)) {
  const recorded: Record<string, string> = {};
  for (const [name, { ui, act: steps }] of Object.entries(cases)) {
    const { container } = render(ui);
    await steps?.(userEvent.setup({ document }), container);
    await act(async () => {});
    recorded[name] = container.innerHTML;
    cleanup();
  }
  writeFileSync(`${OUT}/${group}.json`, `${JSON.stringify(recorded, null, 2)}\n`);
  console.log(`${group}: ${Object.keys(recorded).length} cases`);
}
process.exit(0);
