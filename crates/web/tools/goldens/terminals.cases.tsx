import { OfferPanel } from "~/components/offer-panel/offer-panel.component";
import { TerminalActivate } from "~/components/terminal-activate/terminal-activate.component";
import { STORAGE_API } from "~/lib/storage/storage.config";
import { Route } from "~/routes/terminals";
import { STEAM_ID_A } from "~test/fake-api";
import type { GoldenCase, GoldenCases } from "./cases.types";
import { BROKEN, NEVER, page, served, server } from "./page";

const PANEL = <OfferPanel terminalId="t1" accountId={STEAM_ID_A} />;

function panel(offer: string): GoldenCase {
  return served(PANEL, { [STORAGE_API.terminalOffer]: offer });
}

function terminalsPage(items: string, offer = "offer"): GoldenCase {
  const replies = { [STORAGE_API.items]: items, [STORAGE_API.terminalOffer]: offer };
  return served(page(Route, "/terminals"), replies);
}

export const TERMINAL_CASES: GoldenCases = {
  "activate link": {
    ui: <TerminalActivate itemId="t1" accountId={STEAM_ID_A} name="Terminal" />,
    api: server({}),
  },
  "activate button": {
    ui: (
      <TerminalActivate
        itemId="t1"
        accountId={STEAM_ID_A}
        name="Terminal"
        presentation="button"
      />
    ),
    api: server({}),
  },
  "offer loading": panel(NEVER),
  "offer failed": panel(BROKEN),
  "no offer": panel("noOffer"),
  "offer worth more": panel("offer"),
  "offer worth less": panel("worseOffer"),
  "offer in another currency": panel("euroOffer"),
  "final offer": panel("finalOffer"),
  "the offer after": served(
    PANEL,
    { [STORAGE_API.terminalOffer]: "offer", [STORAGE_API.terminalNextOffer]: "finalOffer" },
    async (user, container) => {
      const next = container.querySelector("button");
      if (next) await user.click(next);
      const tick = container.querySelector("dialog input");
      if (tick) await user.click(tick);
      const confirm = container.querySelector("dialog button:last-of-type");
      if (confirm) await user.click(confirm);
    },
  ),
  // The page keeps responses, so a page that has to wait or fail comes before one that loads.
  "page loading": terminalsPage(NEVER),
  "page failed": terminalsPage(BROKEN),
  "page without terminals": terminalsPage("inventoryWithoutTerminals"),
  "page full": terminalsPage("inventory"),
};
