import { EXTERNAL_PROTOCOLS, INSPECT_LINK_RULE } from "./electron.config.ts";

/** True only for web links; `shell.openExternal` otherwise launches whatever handler the OS has for the scheme (file:, smb:, custom apps). */
export function isSafeExternalUrl(target: string): boolean {
  try {
    return EXTERNAL_PROTOCOLS.includes(new URL(target).protocol);
  } catch {
    return false;
  }
}

/** True only for an inspect link exactly as the server builds it. Matches the raw string: no parsing, no decoding. */
export function isInspectLink(target: string): boolean {
  const { prefix, payload } = INSPECT_LINK_RULE;
  return target.startsWith(prefix) && payload.test(target.slice(prefix.length));
}

/** True when `target` is on exactly the same origin as the local app (a prefix check would also match another port). */
export function isAppUrl(target: string, appUrl: string): boolean {
  try {
    return new URL(target).origin === new URL(appUrl).origin;
  } catch {
    return false;
  }
}
