// Starts a built app, looks at what it serves, starts it a second time and quits it:
//
//   node tests/app/smoke.mjs <app>

import { statSync } from "node:fs";
import { join } from "node:path";

import { check, exitOf, isServing, quit, serving, start, USER_DATA } from "./app.mjs";

const [command] = process.argv.slice(2);

const first = start(command);
const port = await serving();
check(statSync(join(USER_DATA, "data")).isDirectory(), "its data is where the Electron app kept it");

const second = start(command);
check((await exitOf(second, 30)) === 0, "a second start ends by itself");
check(await isServing(port), "the first one keeps running");

quit(first);
check((await exitOf(first, 20)) === 0, "it quits in order");
const isGone = await isServing(port).then(
  () => false,
  () => true,
);
check(isGone, "nothing is served any more");
