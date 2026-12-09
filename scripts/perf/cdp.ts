/** Just enough Chrome DevTools Protocol to evaluate script in the app window. */
import { PERF } from "./perf.config.ts";

export const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

type Reply = {
  readonly id?: number;
  readonly result?: {
    readonly result?: { readonly value?: unknown };
    readonly exceptionDetails?: unknown;
    readonly usedSize?: number;
  };
  readonly error?: unknown;
};
type Target = {
  readonly type: string;
  readonly url: string;
  readonly webSocketDebuggerUrl: string;
};

export type Page = {
  readonly evaluate: <T>(expression: string) => Promise<T>;
  readonly send: (method: string, params?: object) => Promise<unknown>;
  readonly heapBytes: () => Promise<number>;
  readonly screenshot: () => Promise<Buffer>;
  readonly close: () => void;
};

async function findPage(port: number): Promise<Target> {
  const deadline = Date.now() + PERF.timeoutMs;
  while (Date.now() < deadline) {
    try {
      const targets = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()) as Target[];
      const page = targets.find((t) => t.type === "page" && t.url.startsWith("http://127.0.0.1:"));
      if (page) return page;
    } catch {
      // The debugging port is not open yet.
    }
    await sleep(PERF.pollMs);
  }
  throw new Error("The app window never appeared");
}

export async function connect(port: number): Promise<Page> {
  const target = await findPage(port);
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve, { once: true });
    socket.addEventListener("error", reject, { once: true });
  });
  const waiting = new Map<number, (reply: Reply) => void>();
  let nextId = 0;
  socket.addEventListener("message", (event) => {
    const reply = JSON.parse(String(event.data)) as Reply;
    if (reply.id !== undefined) waiting.get(reply.id)?.(reply);
  });
  const send = (method: string, params: object = {}) =>
    new Promise<Reply>((resolve, reject) => {
      const id = ++nextId;
      const timer = setTimeout(() => reject(new Error(`${method} timed out`)), PERF.timeoutMs);
      waiting.set(id, (reply) => {
        clearTimeout(timer);
        waiting.delete(id);
        resolve(reply);
      });
      socket.send(JSON.stringify({ id, method, params }));
    });

  return {
    async evaluate<T>(expression: string): Promise<T> {
      const reply = await send("Runtime.evaluate", {
        expression,
        awaitPromise: true,
        returnByValue: true,
      });
      if (reply.error || reply.result?.exceptionDetails)
        throw new Error(JSON.stringify(reply.error ?? reply.result?.exceptionDetails));
      return reply.result?.result?.value as T;
    },
    send,
    async heapBytes() {
      await send("HeapProfiler.collectGarbage");
      return (await send("Runtime.getHeapUsage")).result?.usedSize ?? 0;
    },
    async screenshot() {
      const reply = (await send("Page.captureScreenshot")) as {
        readonly result?: { readonly data?: string };
      };
      return Buffer.from(reply.result?.data ?? "", "base64");
    },
    close: () => socket.close(),
  };
}
