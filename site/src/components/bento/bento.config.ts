import { TRANSFER_BAR } from "~/components/transfer-bar/transfer-bar.config";
import { TRANSFER_STATUS } from "~/components/transfer-status/transfer-status.config";
import { UNIT_NAME } from "~/components/unit-name/unit-name.config";
import { COPY } from "~/lib/copy/copy.config";
import { MARKETPLACES } from "~/lib/settings/settings.config";
import { STORAGE_LIMITS } from "~/lib/storage/storage.config";
import type { BentoAccount, BentoAccountRow, BentoCard, BentoFile, BentoPlatform } from "./bento.types";

/**
 * Sample prices one item would show on each marketplace. Buff163 is the app's default and matches the
 * sample account used everywhere else on the page; the rest are plausible stand-ins, labelled as samples.
 */
const SAMPLE_PRICES: Readonly<Record<(typeof MARKETPLACES)[number], number>> = {
  buff163: 1062.86,
  csfloat: 1118.34,
  csmoney: 1203.7,
  youpin: 1049.15,
  lisskins: 1087.92,
  skinport: 1141.6,
  steam: 1389.25,
};
const DEFAULT_MARKET_ID = "buff163";

/** Default first, so the static frame and the first frame of the cycle agree. */
const ORDERED_MARKETS = [
  DEFAULT_MARKET_ID,
  ...MARKETPLACES.filter((id) => id !== DEFAULT_MARKET_ID),
] as const;

export const bento = {
  id: "bento",
  eyebrow: "Small on purpose",
  heading: "Everything your inventory needs,",
  accent: "nothing it doesn’t.",
  /** Seconds between neighbouring cards when they reveal. */
  stagger: 0.08,
  /** Cards per visual row, so the stagger restarts on each row. */
  staggerColumns: 3,
  cards: [
    {
      kind: "prices",
      eyebrow: "Your market, your value",
      title: "Seven price sources. Your pick.",
      body: "Choose where prices come from in Settings. Buff163 is the default.",
    },
    {
      kind: "local",
      eyebrow: "On your own computer",
      title: "One SQLite file. All yours.",
      body: "Your inventory and value history stay in a folder on your computer. There is no OpenInventory account and no cloud copy.",
    },
    {
      kind: "capacity",
      eyebrow: "A little room to grow",
      title: "Know what fits.",
      body: "Each storage unit’s 1,000-item capacity is checked before a move begins.",
    },
    {
      kind: "signin",
      eyebrow: "Scan. Confirm. You’re in.",
      title: "Your phone is the key.",
      body: "Scan the QR code in the Steam mobile app. No Steam password stored.",
    },
    {
      kind: "readonly",
      eyebrow: "Look with confidence",
      title: "Never lists, sells or trades.",
      body: "Read-only apart from item moves, storage-unit renames and Terminal actions.",
    },
    {
      kind: "accounts",
      eyebrow: "More than one Steam account",
      title: "Every account, one ledger.",
      body: "Add as many accounts as you own. Each signs in on its own, then view them together or switch to one. Filter by label, and items stay tagged with the account they sit in.",
    },
    {
      kind: "platforms",
      eyebrow: "Make yourself at home",
      title: "An app for your desktop.",
      body: "For macOS 13 or newer on Apple Silicon and Intel, 64-bit Windows, and 64-bit x86 Linux with Vulkan.",
    },
  ] as const satisfies readonly BentoCard[],

  /** Settings > Pricing, in the app's own words. */
  prices: {
    section: COPY.settings.pricing.title,
    currency: {
      label: COPY.settings.pricing.currency,
      hint: COPY.settings.pricing.currencyHint,
      value: "USD",
    },
    marketplace: {
      label: COPY.settings.pricing.marketplace,
      hint: COPY.settings.pricing.marketplaceHint,
    },
    markets: ORDERED_MARKETS.map((id) => ({
      id,
      label: COPY.settings.marketplaces[id],
      price: SAMPLE_PRICES[id],
    })),
    /** The item whose price ticks as the marketplace changes. */
    itemName: "★ Butterfly Knife | Vanilla",
    sampleTag: "Sample prices",
    currencyCode: "USD",
    caption: COPY.dashboard.pricesFrom,
  },

  /** The app's data folder, with the names the app really uses. */
  local: {
    folder: "openinventory/data",
    files: [
      { icon: "database", name: "openinventory.db", note: "Items and value history, SQLite" },
      { icon: "lock", name: "sessions", note: "One Steam login per account" },
      { icon: "sliders", name: "app-settings.json", note: "Your settings" },
    ] as const satisfies readonly BentoFile[],
    /** Items whose thumbnails load in, in order. */
    thumbItems: [
      "★ Butterfly Knife | Vanilla",
      "★ Karambit | Slaughter (Factory New)",
      "★ Sport Gloves | Nocts (Field-Tested)",
      "Tec-9 | Whiteout (Factory New)",
      "M4A1-S | Control Panel (Factory New)",
      "AK-47 | Inheritance (Factory New)",
      "Glock-18 | Gamma Doppler (Factory New)",
    ],
  },

  /** The Steam QR sign-in, using the login card's own strings. */
  signin: {
    title: COPY.signIn.title,
    body: COPY.signIn.body,
    button: COPY.signIn.button,
    waiting: COPY.signIn.waiting,
    connected: COPY.accounts.status.ready,
    qrLabel: COPY.signIn.qrLabel,
  },

  /** A unit-to-unit move on the sample account, drawn with the transfer bar and unit cards. */
  capacity: {
    capacity: STORAGE_LIMITS.unitCapacity,
    fromUnit: "skins",
    toUnit: "random",
    itemName: "Glock-18 | Shinobu (Factory New)",
    itemsWord: COPY.storage.items,
    renameLabel: UNIT_NAME.editLabel,
    bar: {
      selected: TRANSFER_BAR.selectedLabel(1),
      clear: TRANSFER_BAR.clear,
      destination: TRANSFER_BAR.destination,
      move: TRANSFER_BAR.move,
      confirm: TRANSFER_BAR.confirm,
      confirmButton: TRANSFER_BAR.confirmButton,
      back: TRANSFER_BAR.back,
      running: TRANSFER_STATUS.running,
      finished: TRANSFER_STATUS.finished,
      cancel: TRANSFER_STATUS.cancel,
      dismiss: TRANSFER_STATUS.dismiss,
    },
  },

  /** What the app allows on an item row, and what it will never do. */
  readonly: {
    columns: COPY.itemColumns,
    rowItems: ["★ Butterfly Knife | Vanilla", "★ Karambit | Slaughter (Factory New)"],
    unitName: "Trade stock",
    renameLabel: UNIT_NAME.editLabel,
    move: TRANSFER_BAR.move,
    denied: ["List", "Sell", "Trade"],
    lockLabel: "Read-only",
  },

  /** The "All accounts" view, in the app's own words. Account names, labels and values are samples that add up to the dashboard total. */
  accounts: {
    allLabel: COPY.accounts.all,
    summary: COPY.accounts.allSummary,
    partialNotice: COPY.accounts.partialNotice,
    filterAll: COPY.accounts.filterAll,
    filterLabel: COPY.accounts.filterLabel,
    savedLabel: "Saved portfolio value",
    connectedLabel: "Connected inventory",
    selectedLabel: "Account inventory",
    previewLabel: "Featured items",
    savedHint: "Includes last saved value for disconnected accounts.",
    reconnect: COPY.accounts.reconnect,
    selectedAccount: 0,
    thumbSize: 40,
    cycleSeconds: 6,
    column: COPY.accounts.column,
    itemColumn: COPY.itemColumns.item,
    priceColumn: COPY.itemColumns.price,
    statusText: {
      ready: COPY.accounts.status.ready,
      error: COPY.accounts.status.error,
    },
    list: [
      { name: "Main", label: COPY.accounts.labels.main, status: "ready", value: 2418.6 },
      { name: "Swaps", label: COPY.accounts.labels.trade, status: "ready", value: 1201.45 },
      { name: "Cases", label: COPY.accounts.labels.alt, status: "error", value: 425.14 },
    ] as const satisfies readonly BentoAccount[],
    rows: [
      { itemName: "★ Butterfly Knife | Vanilla", account: 0 },
      { itemName: "★ Karambit | Slaughter (Factory New)", account: 1 },
      { itemName: "★ Sport Gloves | Nocts (Field-Tested)", account: 0 },
    ] as const satisfies readonly BentoAccountRow[],
    currencyCode: "USD",
    sampleTag: "Sample accounts",
  },

  platforms: {
    desktopTitle: "OpenInventory",
    imageAlt: "",
    /** Widths the dashboard screenshot is optimised to; the window never shows it wider than ~720px. */
    imageWidths: [480, 720, 1080],
    imageSizes: "(min-width: 700px) 22rem, 80vw",
    items: [
      { name: "macOS", file: ".dmg" },
      { name: "Windows", file: ".exe" },
      { name: "Linux", file: ".AppImage" },
    ] as const satisfies readonly BentoPlatform[],
  },
} as const;
