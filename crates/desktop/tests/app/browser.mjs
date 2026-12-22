// The page of a running Chromium, over its debugging port.

import { check, until } from "./app.mjs";

async function send(url, method, params) {
  const socket = new WebSocket(url);
  await new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve, { once: true });
    socket.addEventListener("error", reject, { once: true });
  });
  const answer = new Promise((resolve) => {
    socket.addEventListener("message", ({ data }) => resolve(JSON.parse(data)), { once: true });
    socket.addEventListener("close", () => resolve({}), { once: true });
  });
  socket.send(JSON.stringify({ id: 1, method, params }));
  const { result, error } = await answer;
  socket.close();
  if (error) throw new Error(`${method}: ${error.message}`);
  return result;
}

const list = async (port, path) => (await fetch(`http://127.0.0.1:${port}/json/${path}`)).json();

/** Waits for the app's page and returns the address it shows. */
export async function pageAt(debugPort) {
  const page = await until("the page opens", 90, async () => {
    const targets = await list(debugPort, "list");
    return targets.find(({ type, url }) => type === "page" && url.startsWith("http://127.0.0.1:"));
  });
  return page.webSocketDebuggerUrl;
}

export async function evaluate(debugPort, expression) {
  const { result, exceptionDetails } = await send(await pageAt(debugPort), "Runtime.evaluate", {
    expression,
    returnByValue: true,
  });
  check(!exceptionDetails, `the page ran ${expression.slice(0, 60)}`);
  return result.value;
}

/** Quits the whole app, as its menu would. */
export async function close(debugPort) {
  const { webSocketDebuggerUrl } = await list(debugPort, "version");
  await send(webSocketDebuggerUrl, "Browser.close", {});
}
