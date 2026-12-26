export const FAQ = {
  title: "Before you install",
  questions: [
    {
      question: "Can it list, sell or trade my skins?",
      answer:
        "No. It never lists, sells, trades or buys anything. The only account actions it can take are moving items with storage units, renaming units, and activating or skipping Terminal offers after you confirm.",
    },
    {
      question: "Where does my Steam login go?",
      answer:
        "Straight to Steam. You approve it in the Steam mobile app, never typing a password here, and the refresh token stays in your local data folder.",
    },
    {
      question: "Can I run it with CS2?",
      answer:
        "Not on the same account. Steam allows one game session per account, so CS2 and OpenInventory bump each other off. Close one and hit Reconnect.",
    },
    {
      question: "Which price feeds does it use?",
      answer:
        "CSGOTrader feeds, defaulting to Buff163. You can switch to Skinport, Steam, CSFloat, CS.MONEY, Youpin898 or LIS-SKINS in Settings. Anything without a listing counts as zero.",
    },
    {
      question: "Will updating from an older build wipe my data?",
      answer:
        "No. It reads the same data folder, so your saved accounts, value history and settings carry straight over.",
    },
    {
      question: "How much does it cost?",
      answer:
        "Free for noncommercial use. The source is available on GitHub under the PolyForm Noncommercial license.",
    },
  ],
} as const;
