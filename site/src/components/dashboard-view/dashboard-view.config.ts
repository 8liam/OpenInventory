import { ACCOUNT } from "../../data/sample/sample.config";
import { count, usd } from "../../utils/format/format";
import type { IconName } from "../icon/icon.types";

const [dollars, cents] = ACCOUNT.total.toFixed(2).split(".");

export const DASHBOARD_VIEW = {
  title: "Dashboard",
  text: "Prices updated just now from Buff163",
  action: { icon: "refresh" satisfies IconName, label: "Refresh" },
  totalLabel: "Total value",
  total: { dollars: count(Number(dollars)), cents: `.${cents}` },
  changes: [
    { amount: "+$31.52", period: "24h", direction: "is-up" },
    { amount: "+$88.10", period: "7d", direction: "is-up" },
    { amount: "\u2212$142.60", period: "30d", direction: "is-down" },
  ],
  parts: [
    { label: "Inventory", value: usd(ACCOUNT.inventory) },
    { label: "Storage units", value: usd(ACCOUNT.units) },
    { label: "Items", value: count(ACCOUNT.items) },
    { label: "Charms", value: usd(ACCOUNT.charms) },
  ],
} as const;
