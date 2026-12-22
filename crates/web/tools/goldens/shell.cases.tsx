import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { act } from "react";
import { AccountActions } from "~/components/account-actions/account-actions.component";
import { AccountGate } from "~/components/account-gate/account-gate.component";
import { AccountRow } from "~/components/account-row/account-row.component";
import { AccountStatus } from "~/components/account-status/account-status.component";
import { AccountStatusDot } from "~/components/account-status-dot/account-status-dot.component";
import { AccountSwitcher } from "~/components/account-switcher/account-switcher.component";
import { AddAccountDialog } from "~/components/add-account-dialog/add-account-dialog.component";
import { AppShellSkeleton } from "~/components/app-shell-skeleton/app-shell-skeleton.component";
import { ConnectionProblem } from "~/components/connection-problem/connection-problem.component";
import { LoginCard } from "~/components/login-card/login-card.component";
import { LoginOutcome } from "~/components/login-outcome/login-outcome.component";
import { RootError } from "~/components/root-error/root-error.component";
import { SignInScreen } from "~/components/sign-in-screen/sign-in-screen.component";
import { SyncError } from "~/components/sync-error/sync-error.component";
import { TransferStatus } from "~/components/transfer-status/transfer-status.component";
import { ALL_ACCOUNTS } from "~/lib/accounts/accounts.config";
import { useAccountSelection } from "~/lib/accounts/account-scope.store";
import { useAddAccountDialog } from "~/lib/accounts/add-account-dialog.store";
import type {
  AccountState,
  AuthState,
  StorageSnapshot,
  TransferState,
} from "~/lib/storage/storage.types";
import { routeTree } from "~/routeTree.gen";
import {
  accountState,
  appSnapshot,
  installFakeApi,
  STEAM_ID_A,
  STEAM_ID_B,
  storageSnapshot,
  type FakeApi,
} from "~test/fake-api";
import type { GoldenCase, GoldenCases } from "./cases.types";
import { routed } from "./items.cases";

const noop = () => {};

function account(steamId: string, displayName: string, snapshot: Partial<StorageSnapshot> = {}) {
  return accountState(steamId, { displayName, snapshot: storageSnapshot(snapshot) });
}
const FAILED: AuthState = { status: "error", message: "Login failed" };
const ALPHA = account(STEAM_ID_A, "Alpha");
const BRAVO = account(STEAM_ID_B, "Bravo");
const BROKEN_ALPHA = account(STEAM_ID_A, "Alpha", { auth: FAILED });
const BROKEN_BRAVO = account(STEAM_ID_B, "Bravo", { auth: FAILED });

type Live = {
  readonly selected?: string;
  readonly accounts: readonly AccountState[];
  readonly login?: AuthState;
};

/**
 * Draws `ui` with these accounts live, then takes further steps. The live state is kept outside the
 * components, so every case sets all of it.
 */
function live(
  ui: GoldenCase["ui"],
  { selected, accounts, login = { status: "signed-out" } }: Live,
  steps?: GoldenCase["act"],
): GoldenCase {
  let api: FakeApi;
  return {
    ui,
    before: () => {
      api = installFakeApi();
    },
    act: async (user, container) => {
      await act(async () => {
        useAccountSelection.setState({ selected });
        useAddAccountDialog.setState({ open: false, target: undefined, outcome: undefined });
      });
      await api.push({ ...appSnapshot(accounts), login });
      await steps?.(user, container);
      api.restore();
    },
  };
}

async function gate(pathname: string, state: Live): Promise<GoldenCase> {
  const ui = (
    <AccountGate pathname={pathname}>
      <p>page</p>
    </AccountGate>
  );
  return live((await routed(ui)).ui, state);
}

/** The whole app at `url`, with its real routes. */
async function app(url: string): Promise<GoldenCase["ui"]> {
  const history = createMemoryHistory({ initialEntries: [url] });
  const router = createRouter({ routeTree, history });
  await router.load();
  return <RouterProvider router={router} />;
}

const RUNNING: TransferState = {
  status: "running",
  total: 1200,
  done: 4,
  fromName: "Inventory",
  toName: "Unit A",
  plan: null,
};
const FINISHED: TransferState = {
  status: "finished",
  total: 10,
  done: 8,
  fromName: "Inventory",
  toName: "Unit A",
  cancelled: false,
  failures: [],
  plan: null,
};
const FAILURES = Array.from({ length: 6 }, (_, index) => ({
  itemId: String(index),
  name: `Item ${index}`,
  reason: "locked",
}));

function transfers(...running: readonly TransferState[]): GoldenCase {
  const owners = [
    [STEAM_ID_A, "Alpha"],
    [STEAM_ID_B, "Bravo"],
  ] as const;
  const accounts = running.map((transfer, index) => {
    const [id, name] = owners[index] ?? owners[0];
    return account(id, name, { transfer });
  });
  return live(<TransferStatus />, { accounts });
}

function card(login: AuthState) {
  return <LoginCard login={login} title="Title" body="Body text" buttonLabel="Show it" />;
}

const outcome = (steamId: string, added: boolean, target?: string) =>
  live(<LoginOutcome />, { selected: STEAM_ID_A, accounts: [ALPHA, BRAVO] }, () =>
    act(async () => useAddAccountDialog.setState({ outcome: { steamId, added, target } })),
  );

export const SHELL_CASES: GoldenCases = {
  "shell skeleton": { ui: <AppShellSkeleton /> },
  "dot with hidden text": { ui: <AccountStatusDot status="error" /> },
  "dot with text": { ui: <AccountStatusDot status="connecting" showText /> },
  "dot with its own text": { ui: <AccountStatusDot status="idle" text="3 accounts" showText /> },
  "dot alone": { ui: <AccountStatusDot status="ready" decorative /> },
  "problem disconnected": { ui: <ConnectionProblem reason="disconnected" /> },
  "problem incompatible": { ui: <ConnectionProblem reason="incompatible" /> },
  "root error": { ui: <RootError error={new Error("kaput")} /> },
  "root error without a detail": { ui: <RootError error={{ code: 1 }} /> },
  "login signed out": { ui: card({ status: "signed-out" }) },
  "login with a code": { ui: card({ status: "qr-pending", qrSvg: "<svg></svg>" }) },
  "login connecting": { ui: card({ status: "connecting", detail: "Logging in" }) },
  "login failed": { ui: card(FAILED) },
  "sign in screen": { ui: <SignInScreen login={{ status: "signed-out" }} /> },
  "account actions": { ui: <AccountActions steamId={STEAM_ID_A} /> },
  "account status failed": { ui: <AccountStatus account={BROKEN_ALPHA} /> },
  "account status connecting": {
    ui: (
      <AccountStatus
        account={account(STEAM_ID_A, "Alpha", {
          auth: { status: "connecting", detail: "Logging on" },
        })}
      />
    ),
  },
  "account status idle": {
    ui: <AccountStatus account={account(STEAM_ID_A, "Alpha", { auth: { status: "idle" } })} />,
  },
  "account row": { ui: <AccountRow account={ALPHA} onRemoved={noop} /> },
  "account row failed": {
    ui: <AccountRow account={{ ...BROKEN_ALPHA, label: "trade" }} onRemoved={noop} />,
  },
  "sync error": live(<SyncError />, {
    accounts: [account(STEAM_ID_A, "Alpha", { syncError: "boom" })],
  }),
  "sync error retrying among accounts": live(<SyncError />, {
    accounts: [ALPHA, account(STEAM_ID_B, "Bravo", { syncError: "boom", loadingUnits: true })],
  }),
  "no transfer": transfers({ status: "idle" }),
  "transfer running": transfers(RUNNING),
  "transfer plan running": transfers({ ...RUNNING, plan: { step: 2, steps: 3 } }),
  "transfer cancelled": transfers({ ...FINISHED, cancelled: true }),
  "transfer with failures": transfers({ ...FINISHED, failures: FAILURES }),
  "transfer plan finished among accounts": transfers(
    { ...FINISHED, plan: { step: 1, steps: 1 } },
    RUNNING,
  ),
  "outcome added": outcome(STEAM_ID_B, true),
  "outcome reconnected": outcome(STEAM_ID_A, false, STEAM_ID_A),
  "outcome other account": outcome(STEAM_ID_B, false, STEAM_ID_A),
  "add account dialog": live(<AddAccountDialog />, { accounts: [ALPHA] }, () =>
    act(async () => useAddAccountDialog.getState().openAdd()),
  ),
  "sign in again dialog": live(<AddAccountDialog />, { accounts: [ALPHA], login: FAILED }, () =>
    act(async () => useAddAccountDialog.getState().openReauth(STEAM_ID_A)),
  ),
  "switcher with one account": live(<AccountSwitcher className="px-3" />, { accounts: [ALPHA] }),
  "switcher on one of two": live(<AccountSwitcher className="px-3" />, {
    selected: STEAM_ID_B,
    accounts: [ALPHA, BROKEN_BRAVO],
  }),
  "switcher open on all": live(
    <AccountSwitcher />,
    { selected: ALL_ACCOUNTS, accounts: [{ ...ALPHA, label: "main" }, BROKEN_BRAVO] },
    async (user, container) => {
      const trigger = container.querySelector("button");
      if (trigger) await user.click(trigger);
    },
  ),
  "gate asks for one account": await gate("/storage", {
    selected: ALL_ACCOUNTS,
    accounts: [ALPHA, BROKEN_BRAVO],
  }),
  "gate waits for an account": await gate("/", { accounts: [BROKEN_ALPHA] }),
  "gate with one broken account": await gate("/items", {
    selected: ALL_ACCOUNTS,
    accounts: [ALPHA, BROKEN_BRAVO],
  }),
  "gate with one idle account": await gate("/items", {
    selected: ALL_ACCOUNTS,
    accounts: [ALPHA, account(STEAM_ID_B, "Bravo", { auth: { status: "idle" } })],
  }),
  "gate open": await gate("/items", { accounts: [ALPHA] }),
  "app signed out": live(await app("/settings?tab=items"), { accounts: [] }),
  "app settings items": live(await app("/settings?tab=items"), { accounts: [ALPHA] }),
  "app settings pricing": live(await app("/settings?tab=pricing"), { accounts: [ALPHA] }),
  "app settings accounts": live(await app("/settings?tab=accounts"), {
    selected: STEAM_ID_A,
    accounts: [ALPHA, BROKEN_BRAVO],
  }),
  "app settings data": live(await app("/settings?tab=data"), { accounts: [ALPHA] }),
};
