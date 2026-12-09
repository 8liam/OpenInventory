import { app, utilityProcess } from "electron";
import { join } from "node:path";
import { COMPRESSION_OFF, ENV } from "../server/server.config.ts";
import { SERVER_HOST, SERVER_PROCESS, SERVER_RESTART } from "./electron.config.ts";
import type { RunningServer, StartServerOptions } from "./electron.types.ts";
import { resolveServerPort } from "./server-port.ts";
import { superviseServer } from "./server-supervisor.ts";

async function waitUntilServing(url: string, hasExited: () => boolean): Promise<void> {
  const deadline = Date.now() + SERVER_PROCESS.startupTimeoutMs;
  while (Date.now() < deadline) {
    if (hasExited()) throw new Error("Server process exited during startup");
    try {
      await fetch(url);
      return;
    } catch {
      await new Promise((r) => setTimeout(r, SERVER_PROCESS.pollIntervalMs));
    }
  }
  throw new Error("Timed out waiting for the server to start");
}

/** Runs the bundled OpenInventory API + web app in an isolated process on a local port kept across launches. */
export async function startServer({
  onSpawn,
  onGiveUp,
}: StartServerOptions): Promise<RunningServer> {
  const port = await resolveServerPort(app.getPath("userData"), SERVER_HOST);
  const root = app.getAppPath();
  const url = `http://${SERVER_HOST}:${port}`;
  // Restarts reuse the port, so the open window reconnects to the same URL.
  const spawn = () =>
    utilityProcess.fork(join(root, ...SERVER_PROCESS.entry), [], {
      serviceName: SERVER_PROCESS.serviceName,
      stdio: "inherit",
      env: {
        ...process.env,
        [ENV.host]: SERVER_HOST,
        [ENV.port]: String(port),
        [ENV.dataDir]: join(app.getPath("userData"), SERVER_PROCESS.dataSubdir),
        [ENV.webDir]: join(root, ...SERVER_PROCESS.webDir),
        [ENV.compression]: COMPRESSION_OFF,
      },
    });
  const supervised = superviseServer({
    spawn,
    waitUntilServing: (hasExited) => waitUntilServing(url, hasExited),
    policy: SERVER_RESTART,
    onGiveUp,
  });
  // The first process is already forked here, so work done now overlaps its startup.
  onSpawn(url);
  const { stop } = await supervised;
  return { url, stop };
}
