import { readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { join } from "node:path";
import { z } from "zod";
import { SERVER_PORT } from "./electron.config.ts";

const portFileSchema = z.object({
  port: z.number().int().min(SERVER_PORT.min).max(SERVER_PORT.max),
});

/** Binds the port briefly and returns it (0 picks a random one), or rejects if it is taken. */
function probePort(port: number, host: string): Promise<number> {
  return new Promise((resolve, reject) => {
    const probe = createServer();
    probe.once("error", reject);
    probe.listen(port, host, () => {
      const address = probe.address();
      probe.close(() =>
        typeof address === "object" && address
          ? resolve(address.port)
          : reject(new Error("Could not allocate a port")),
      );
    });
  });
}

function readSavedPort(file: string): number | undefined {
  try {
    return portFileSchema.parse(JSON.parse(readFileSync(file, "utf8"))).port;
  } catch {
    return undefined;
  }
}

/**
 * The renderer's origin includes the port, and localStorage is kept per origin, so each launch
 * reuses the saved port. If it is busy this launch takes another and leaves the file alone, so a
 * one-off clash does not lose the saved origin's data.
 */
export async function resolveServerPort(dataDir: string, host: string): Promise<number> {
  const file = join(dataDir, SERVER_PORT.fileName);
  const saved = readSavedPort(file);
  if (saved !== undefined) return probePort(saved, host).catch(() => probePort(0, host));
  const port = await probePort(0, host);
  try {
    writeFileSync(file, JSON.stringify({ port }));
  } catch (error) {
    console.warn("[server] could not save the port", error);
  }
  return port;
}
