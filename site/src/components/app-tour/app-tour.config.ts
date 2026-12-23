export const APP_TOUR = {
  title: "See your whole CS2 inventory.",
  lede: "Approve sign-in on the Steam mobile app, for one account or several. OpenInventory reads your storage units and tracks their value over time.",
  group: "tour",
  listLabel: "Pick a part of the app",
  windowLabel: "OpenInventory with sample data",
  itemRows: 10,
  parts: [
    {
      view: "items",
      title: "Items",
      text: "Your inventory and every storage unit in one table, with floats, stickers and charms. Filter by unit or type, or sort by price.",
    },
    {
      view: "worth",
      title: "Worth",
      text: "See your total split by type, rarity, wear and unit, with 24h, 7d and 30d changes. A snapshot saves every hour while the app is open.",
    },
    {
      view: "cases",
      title: "Cases",
      text: "Read straight from your Steam history: the cases you opened, your rarest pulls, and how deep your current gold drought is.",
    },
    {
      view: "tradeup",
      title: "Trade-up",
      text: "Drop in five or ten skins to check outcome odds, input cost and expected return. It only runs the math; try it right here.",
    },
  ],
} as const;
