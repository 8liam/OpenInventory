/**
 * Records every endpoint's answers, or checks a server against the recorded ones.
 *
 *   node scripts/parity/api.ts                       record from the TypeScript server
 *   node scripts/parity/api.ts --check               compare the TypeScript server with the goldens
 *   node scripts/parity/api.ts --check --server "<command>"   compare any other server
 *   node scripts/parity/api.ts --only items,static   limit either to some suites
 */
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { parseArgs } from "node:util";
import { send } from "./api/api-client.ts";
import type { ApiGolden, ApiSuite, RecordedStep } from "./api/api.types.ts";
import { firstDifferences, formatJson } from "./api/json.ts";
import { HTTP_SUITES } from "./api/suites/http.ts";
import { READ_SUITES } from "./api/suites/read.ts";
import { WRITE_SUITES } from "./api/suites/write.ts";
import { PATHS } from "./parity.config.ts";
import { startServer } from "./server.ts";

const MAX_DIFFERENCES = 5;

async function record(suite: ApiSuite, command?: readonly string[]): Promise<ApiGolden> {
  const { steps, webDir, ...rest } = suite;
  const server = await startServer({ ...suite, ...(command ? { command } : {}) });
  const exchanges: RecordedStep[] = [];
  try {
    for (const step of steps) {
      const { name, ...request } = step;
      const response = await send(server.port, step).catch((error: unknown) => {
        throw new Error(`${suite.name} / ${name} failed\n${server.log()}`, { cause: error });
      });
      exchanges.push({ name, request, response });
    }
  } finally {
    await server.stop();
  }
  // Through JSON, so what is compared is exactly what a golden file can hold.
  return JSON.parse(
    JSON.stringify({ ...rest, servesStaticSite: webDir !== undefined, exchanges }),
  ) as ApiGolden;
}

/** Prints every exchange that differs and returns how many did. */
function report(golden: ApiGolden, actual: ApiGolden): number {
  let failed = 0;
  for (const [index, expected] of golden.exchanges.entries()) {
    const differences = firstDifferences(expected, actual.exchanges[index], MAX_DIFFERENCES);
    if (differences.length === 0) continue;
    failed += 1;
    console.error(`FAIL ${golden.name} / ${expected.name}`);
    for (const line of differences) console.error(`     ${line}`);
  }
  const extra = actual.exchanges.length - golden.exchanges.length;
  if (extra > 0) console.error(`FAIL ${golden.name}: ${extra} exchanges have no golden`);
  return failed + Math.max(0, extra);
}

const { values } = parseArgs({
  options: {
    check: { type: "boolean", default: false },
    server: { type: "string" },
    only: { type: "string" },
  },
});
const only = values.only?.split(",");
const suites = [...READ_SUITES, ...WRITE_SUITES, ...HTTP_SUITES].filter(
  (suite) => only?.includes(suite.name) ?? true,
);
if (suites.length === 0) throw new Error("No suite has that name");
if (values.server && !values.check)
  throw new Error("--server needs --check: goldens come from Node");
await mkdir(PATHS.apiGoldens, { recursive: true });

let exchanges = 0;
let failures = 0;
for (const suite of suites) {
  const actual = await record(suite, values.server?.split(" "));
  const file = join(PATHS.apiGoldens, `${suite.name}.json`);
  exchanges += actual.exchanges.length;
  if (values.check)
    failures += report(JSON.parse(await readFile(file, "utf8")) as ApiGolden, actual);
  else await writeFile(file, formatJson(actual));
}
const verb = values.check ? "checked" : "recorded";
console.log(`${exchanges} exchanges ${verb} in ${suites.length} suites, ${failures} different`);
process.exitCode = failures > 0 ? 1 : 0;
