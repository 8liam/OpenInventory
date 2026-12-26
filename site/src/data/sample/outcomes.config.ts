import type { TradeOutcome } from "./sample.types";

/** What five of the trade-up demo's skins can turn into, priced for `OUTCOME_BASE_FLOAT`. */
export const TRADE_OUTCOMES: readonly TradeOutcome[] = [
  {
    weapon: "★ Bowie Knife",
    skin: "Tiger Tooth",
    odds: 0.1369,
    price: 420.9,
    rarity: "covert",
    picture: [4, 2],
  },
  {
    weapon: "★ Falchion Knife",
    skin: "Slaughter",
    odds: 0.2,
    price: 150.2,
    rarity: "covert",
    picture: [7, 1],
  },
  {
    weapon: "★ Falchion Knife",
    skin: "Fade",
    odds: 0.2,
    price: 139.9,
    rarity: "covert",
    picture: [0, 2],
  },
  {
    weapon: "★ Falchion Knife",
    skin: "Case Hardened",
    odds: 0.2,
    price: 110.4,
    rarity: "covert",
    picture: [1, 2],
  },
  {
    weapon: "★ Falchion Knife",
    skin: "Crimson Web",
    odds: 0.15,
    price: 98.3,
    rarity: "covert",
    picture: [2, 2],
  },
  {
    weapon: "★ Falchion Knife",
    skin: "Night",
    odds: 0.0631,
    price: 92.6,
    rarity: "covert",
    picture: [3, 2],
  },
];
