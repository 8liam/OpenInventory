import type { SupervisorOptions } from "./electron.types.ts";

/**
 * Keeps the server process alive. The first start rejects on failure; after that an unexpected exit
 * is restarted a bounded number of times before giving up. `stop` ends it for good.
 */
export async function superviseServer({
  spawn,
  waitUntilServing,
  policy,
  onGiveUp,
}: SupervisorOptions): Promise<{ stop: () => void }> {
  let stopped = false;
  let attempts = 0;
  let kill: () => void = () => undefined;
  let retry: ReturnType<typeof setTimeout> | undefined;

  async function launch(): Promise<void> {
    const child = spawn();
    let exited = false;
    let serving = false;
    let servingSince = 0;
    kill = () => void child.kill();
    child.once("exit", () => {
      exited = true;
      if (!serving) return;
      if (Date.now() - servingSince >= policy.stableUptimeMs) attempts = 0;
      restart();
    });
    try {
      await waitUntilServing(() => exited);
      if (exited) throw new Error("Server process exited during startup");
    } catch (error) {
      child.kill();
      throw error;
    }
    serving = true;
    servingSince = Date.now();
  }

  function restart(): void {
    if (stopped) return;
    if (attempts >= policy.maxAttempts) {
      onGiveUp();
      return;
    }
    attempts += 1;
    retry = setTimeout(() => {
      launch().catch((error: unknown) => {
        console.warn("[server] restart failed", error);
        restart();
      });
    }, policy.delayMs);
  }

  await launch();
  return {
    stop: () => {
      stopped = true;
      clearTimeout(retry);
      kill();
    },
  };
}
