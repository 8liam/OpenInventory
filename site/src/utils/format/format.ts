import { LOCALE } from "./format.config";

const cents = { minimumFractionDigits: 2, maximumFractionDigits: 2 } as const;

/** "$1,062.86", or "-$3.10" below zero. */
export const usd = (amount: number): string =>
  `${amount < 0 ? "-" : ""}$${Math.abs(amount).toLocaleString(LOCALE, cents)}`;

/** "1,675" */
export const count = (amount: number): string => amount.toLocaleString(LOCALE);

/** "20.0%" for 0.2 */
export const percent = (share: number, digits: number): string =>
  `${(share * 100).toFixed(digits)}%`;

/** "Oct 19", the same in every time zone. */
export const monthDay = (time: number): string =>
  new Date(time).toLocaleDateString(LOCALE, { month: "short", day: "numeric", timeZone: "UTC" });
