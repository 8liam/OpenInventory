/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { test } from "node:test";
import { buildInspectLink } from "../server/items/inspect-link.ts";
import { INSPECT_LINK_RULE } from "./electron.config.ts";
import { isAppUrl, isInspectLink, isSafeExternalUrl } from "./navigation.ts";

test("only http(s) links may leave the app", () => {
  assert.equal(isSafeExternalUrl("https://github.com/8liam/OpenInventory"), true);
  assert.equal(isSafeExternalUrl("http://example.com"), true);
  for (const bad of [
    "file:///etc/passwd",
    "smb://host/share",
    "ms-msdt:/id",
    "javascript:1",
    "x",
  ]) {
    assert.equal(isSafeExternalUrl(bad), false, bad);
  }
});

test("app URL match is by origin, not string prefix", () => {
  const app = "http://127.0.0.1:4174";
  assert.equal(isAppUrl("http://127.0.0.1:4174/dashboard", app), true);
  assert.equal(isAppUrl("http://127.0.0.1:41740/", app), false);
  assert.equal(isAppUrl("http://127.0.0.1:4174.evil.com/", app), false);
  assert.equal(isAppUrl("not a url", app), false);
});

test("the inspect link the server builds may leave the app", () => {
  const link = buildInspectLink(
    { id: "123", def_index: 7, paint_index: 44, paint_wear: 0.25 },
    "76561198000000000",
  );
  assert.ok(link !== null);
  assert.equal(isInspectLink(link), true);
});

test("every other steam link and every variant of the prefix is rejected", () => {
  const { prefix } = INSPECT_LINK_RULE;
  const command = "steam://run/730//+csgo_econ_action_preview";
  for (const bad of [
    "steam://",
    "steam://open/console",
    "steam://rungameid/730",
    "steam://run/730",
    "steam://run/730//+quit",
    command,
    `${command}ABCD`,
    `${command}_x%20ABCD`,
    `${command} ABCD`,
    `${command}%2520ABCD`,
    `STEAM${prefix.slice("steam".length)}ABCD`,
    prefix.replace("730", "7300") + "ABCD",
    prefix.replace("+", "%2B") + "ABCD",
    prefix.replace("//+", "/%2F+") + "ABCD",
    prefix,
    `${prefix}abcd`,
    `${prefix}ABCD%20+quit`,
    `${prefix}ABCD +quit`,
    `${prefix}ABCD%0A`,
    `${prefix}ABCD\n`,
    `${prefix}ABCD/../../open/console`,
    `${prefix}ABCD?x=1`,
    `${prefix}ABCD#x`,
    ` ${prefix}ABCD`,
    `https://example.com/${prefix}ABCD`.replace("https:", "x-app:"),
  ]) {
    assert.equal(isInspectLink(bad), false, JSON.stringify(bad));
    assert.equal(isSafeExternalUrl(bad), false, JSON.stringify(bad));
  }
});
