const REPO = "https://github.com/8liam/OpenInventory";

export const SITE = {
  name: "OpenInventory",
  url: "https://openinventory.unsurf.sh",
  title: "OpenInventory: CS2 inventory and storage units on desktop",
  description:
    "Free CS2 desktop app for macOS, Windows and Linux. Browse storage units, check floats and Buff163 prices, and move items without launching the game.",
  themeColor: "#020403",
  shareImage: {
    path: "/og.jpg",
    type: "image/jpeg",
    width: 1200,
    height: 630,
    alt: "OpenInventory dashboard in a dark storage hall, showing total CS2 inventory value, value history and storage units.",
  },
} as const;

export const LINKS = {
  repo: REPO,
  releases: `${REPO}/releases`,
  latestRelease: `${REPO}/releases/latest`,
  issues: `${REPO}/issues`,
  license: `${REPO}/blob/main/LICENSE`,
} as const;

/** Ids of the page's sections, so links and sections cannot drift apart. */
export const SECTIONS = {
  top: "top",
  app: "app",
  units: "units",
  privacy: "privacy",
  download: "download",
  faq: "faq",
} as const;
