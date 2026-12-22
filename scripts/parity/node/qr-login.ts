/** Stands in for `server/accounts/qr-login.ts`: the QR sign-in follows the scenario. */
import type { QrLogin } from "../../../server/accounts/qr-login.ts";
import type { SavedSession } from "../../../server/steam/session-file.ts";
import type { AuthState } from "../../../src/lib/storage/storage.types.ts";
import { gatewayFile, scenario } from "./scenario.ts";

const SIGNED_OUT: AuthState = { status: "signed-out" };

export function createQrLogin(onAuthenticated: (session: SavedSession) => void): QrLogin {
  let state = scenario.login as AuthState;
  const listeners = new Set<() => void>();
  function setState(next: AuthState): void {
    state = next;
    for (const listener of listeners) listener();
  }
  return {
    getState: () => state,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    cancel: () => setState(SIGNED_OUT),
    async start() {
      setState((scenario.loginStart as AuthState | undefined) ?? SIGNED_OUT);
      const added = scenario.loginAdds ? gatewayFile[scenario.loginAdds] : undefined;
      if (!added) return;
      setState(SIGNED_OUT);
      onAuthenticated(added.session);
    },
  };
}
