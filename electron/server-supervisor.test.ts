/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { test } from "node:test";
import { superviseServer } from "./server-supervisor.ts";

const POLICY = { maxAttempts: 3, delayMs: 1, stableUptimeMs: 60_000 } as const;
const settle = () => new Promise((resolve) => setTimeout(resolve, 20));

function fakeServer() {
  const children: { exit: () => void; killed: boolean }[] = [];
  const state = { failStarts: false, gaveUp: 0 };
  const options = {
    spawn: () => {
      let onExit = () => {};
      const child = { exit: () => onExit(), killed: false };
      children.push(child);
      return {
        once: (_event: "exit", listener: () => void) => void (onExit = listener),
        kill: () => {
          child.killed = true;
          onExit();
          return true;
        },
      };
    },
    waitUntilServing: async () => {
      if (state.failStarts) throw new Error("no start");
    },
    policy: POLICY,
    onGiveUp: () => void (state.gaveUp += 1),
  };
  const crash = async () => {
    children.at(-1)?.exit();
    await settle();
  };
  return { children, state, options, crash };
}

test("a server that dies after startup is started again", async () => {
  const server = fakeServer();
  const { stop } = await superviseServer(server.options);
  await server.crash();
  assert.equal(server.children.length, 2);
  stop();
});

test("restarts are bounded and giving up is reported once", async (t) => {
  t.mock.method(console, "warn", () => {});
  const server = fakeServer();
  await superviseServer(server.options);
  server.state.failStarts = true;
  await server.crash();
  await settle();
  assert.equal(server.children.length, 1 + POLICY.maxAttempts);
  assert.equal(server.state.gaveUp, 1);
});

test("a server that keeps crashing right after serving also runs out of attempts", async () => {
  const server = fakeServer();
  await superviseServer(server.options);
  for (let i = 0; i <= POLICY.maxAttempts; i += 1) await server.crash();
  assert.equal(server.children.length, 1 + POLICY.maxAttempts);
  assert.equal(server.state.gaveUp, 1);
});

test("a long enough run earns a fresh set of attempts", async () => {
  const server = fakeServer();
  const { stop } = await superviseServer({
    ...server.options,
    policy: { ...POLICY, stableUptimeMs: 0 },
  });
  for (let i = 0; i <= POLICY.maxAttempts; i += 1) await server.crash();
  assert.equal(server.state.gaveUp, 0);
  stop();
});

test("stopping never restarts", async () => {
  const server = fakeServer();
  const { stop } = await superviseServer(server.options);
  stop();
  await settle();
  assert.equal(server.children.length, 1);
  assert.equal(server.children[0]?.killed, true);
});

test("stopping cancels a pending restart", async () => {
  const server = fakeServer();
  const { stop } = await superviseServer(server.options);
  server.children[0]?.exit();
  stop();
  await settle();
  assert.equal(server.children.length, 1);
});

test("a failed first start rejects without retrying", async () => {
  const server = fakeServer();
  server.state.failStarts = true;
  await assert.rejects(superviseServer(server.options));
  await settle();
  assert.equal(server.children.length, 1);
  assert.equal(server.state.gaveUp, 0);
});
