export const PRIVACY = {
  title: "Your data stays on your disk.",
  lede: "No OpenInventory account, no server of ours. Your items and history sit in a local SQLite file. The app talks to Steam, price feeds and GitHub.",
  rows: [
    {
      label: "It can",
      color: "#a0ff69",
      tags: ["Move items", "Rename storage units", "Activate or skip Terminal offers"],
      text: "Nothing else writes to your account. Terminal actions cannot be undone, so the app asks you to confirm first.",
    },
    {
      label: "It never",
      color: "#dfe9de",
      tags: ["Lists", "Sells", "Trades", "Buys"],
      text: "Trade-up only calculates EV and odds.",
    },
    {
      label: "Stored on your disk",
      color: "#afc0b4",
      tags: ["Items and floats", "Value history", "Steam sign-in token"],
      text: "Whoever gets the token file can act as your account until you remove it in Settings. Only macOS and Linux limit that file to your user.",
    },
    {
      label: "One session",
      color: "#8ea497",
      tags: ["CS2", "OpenInventory"],
      text: "Steam allows one game session per account. If CS2 is running on the same account, close one of them and press Reconnect.",
    },
  ],
} as const;
