/** Starts a server under test on a scenario's fixture, waits for it, and stops it. */
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { writeDataDir } from "./fixture.ts";
import { CLOCK_MS, PARITY_ENV, PATHS, SERVER, SERVER_ENV, TIME_ZONE } from "./parity.config.ts";

/** The TypeScript server. `--server "<command>"` replaces it with any other. */
export const NODE_SERVER = [
  process.execPath,
  "--import",
  join(PATHS.root, "scripts/parity/node/preload.ts"),
  join(PATHS.root, "server/index.ts"),
] as const;

export type RunningServer = {
  readonly port: number;
  readonly baseUrl: string;
  readonly log: () => string;
  readonly stop: () => Promise<void>;
};

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

async function freePort(): Promise<number> {
  const probe = createServer().listen(0, SERVER.host);
  await once(probe, "listening");
  const address = probe.address();
  probe.close();
  await once(probe, "close");
  if (address === null || typeof address === "string") throw new Error("No free port");
  return address.port;
}

export async function startServer(options: {
  readonly scenario: string;
  readonly command?: readonly string[];
  readonly webDir?: string;
  /** Run against the seeded database before the server starts. */
  readonly sql?: string;
  readonly env?: Readonly<Record<string, string>>;
}): Promise<RunningServer> {
  const [program, ...args] = options.command ?? NODE_SERVER;
  if (!program) throw new Error("The server command is empty");
  const dataDir = await mkdtemp(join(tmpdir(), "oi-parity-"));
  await writeDataDir(dataDir, options.scenario, options.sql);
  const port = await freePort();
  // Nothing of the caller's own OPENINVENTORY_* settings may leak in, above all the data dir.
  const inherited = Object.fromEntries(
    Object.entries(process.env).filter(([name]) => !name.startsWith("OPENINVENTORY_")),
  );
  const child = spawn(program, args, {
    cwd: PATHS.root,
    stdio: ["ignore", "pipe", "pipe"],
    env: {
      ...inherited,
      TZ: TIME_ZONE,
      [PARITY_ENV.clockMs]: String(CLOCK_MS),
      [PARITY_ENV.fixtureDir]: PATHS.fixture,
      [PARITY_ENV.scenario]: options.scenario,
      [SERVER_ENV.host]: SERVER.host,
      [SERVER_ENV.port]: String(port),
      [SERVER_ENV.dataDir]: dataDir,
      ...(options.webDir ? { [SERVER_ENV.webDir]: options.webDir } : {}),
      ...options.env,
    },
  });
  let output = "";
  child.stdout.on("data", (chunk) => (output += String(chunk)));
  child.stderr.on("data", (chunk) => (output += String(chunk)));
  const exited = once(child, "exit");
  const stop = async () => {
    if (child.exitCode === null && child.signalCode === null) {
      child.kill("SIGTERM");
      const force = setTimeout(() => child.kill("SIGKILL"), SERVER.stopTimeoutMs);
      await exited;
      clearTimeout(force);
    }
    await rm(dataDir, { recursive: true, force: true });
  };
  const baseUrl = `http://${SERVER.host}:${port}`;
  const deadline = Date.now() + SERVER.startTimeoutMs;
  for (;;) {
    const up = await fetch(`${baseUrl}/healthz`).then(
      (response) => response.ok,
      () => false,
    );
    if (up) return { port, baseUrl, log: () => output, stop };
    if (child.exitCode !== null || Date.now() > deadline) {
      await stop();
      throw new Error(`The server did not start on "${options.scenario}":\n${output}`);
    }
    await sleep(SERVER.pollMs);
  }
}
