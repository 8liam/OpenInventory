/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, test } from "node:test";
import { SERVER_HOST, SERVER_PORT } from "./electron.config.ts";
import { resolveServerPort } from "./server-port.ts";

function occupy(port: number): Promise<{ port: number; close: () => Promise<void> }> {
  return new Promise((resolve, reject) => {
    const server = createServer();
    server.once("error", reject);
    server.listen(port, SERVER_HOST, () => {
      const address = server.address();
      assert.ok(typeof address === "object" && address);
      resolve({
        port: address.port,
        close: () => new Promise((done) => server.close(() => done())),
      });
    });
  });
}

describe("resolveServerPort", () => {
  let dir: string;
  let file: string;
  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "oi-port-"));
    file = join(dir, SERVER_PORT.fileName);
  });
  afterEach(() => rmSync(dir, { recursive: true, force: true }));

  const resolve = () => resolveServerPort(dir, SERVER_HOST);

  test("the first launch saves its port and the next launch reuses it", async () => {
    const first = await resolve();
    assert.deepEqual(JSON.parse(readFileSync(file, "utf8")), { port: first });
    assert.equal(await resolve(), first);
  });

  test("a busy saved port falls back without overwriting the file", async () => {
    const holder = await occupy(0);
    const saved = JSON.stringify({ port: holder.port });
    writeFileSync(file, saved);
    try {
      assert.notEqual(await resolve(), holder.port);
      assert.equal(readFileSync(file, "utf8"), saved);
    } finally {
      await holder.close();
    }
    assert.equal(await resolve(), holder.port);
  });

  for (const content of ["nonsense", '{"port":"4000"}', '{"port":80}', '{"port":70000}', "{}"]) {
    test(`invalid file content ${content} is replaced`, async () => {
      writeFileSync(file, content);
      const port = await resolve();
      assert.deepEqual(JSON.parse(readFileSync(file, "utf8")), { port });
    });
  }

  test("an unwritable data directory still yields a port", async () => {
    writeFileSync(file, "x");
    const port = await resolveServerPort(file, SERVER_HOST);
    assert.ok(port > 0);
  });
});
