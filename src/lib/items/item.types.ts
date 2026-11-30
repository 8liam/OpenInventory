import type { TRADE_UP_FINDER } from "../storage/storage.config.ts";

export type StickerView = {
  readonly name: string;
  readonly imageUrl: string | null;
  /** Market listing name used to price the sticker, when it has one. */
  readonly marketHashName: string | null;
  /** What the sticker sells for on its own, in the chosen currency; null when unpriced. */
  readonly price: number | null;
};

/** A charm attached to a weapon (or, for a loose charm, the charm itself). */
export type CharmView = {
  readonly name: string;
  readonly imageUrl: string | null;
  /** The charm's pattern seed, when the GC reports one. */
  readonly pattern: number | null;
  /** Highlight reel of a souvenir charm, when it has one. */
  readonly videoUrl: string | null;
  /** Market listing name used to price the charm, when it has one. */
  readonly marketHashName: string | null;
  /** What the charm sells for on its own, in the chosen currency; null when unpriced. */
  readonly price: number | null;
};

/** The state of a Terminal (the CS2 case system): sealed, or activated and counting down. */
export type TerminalView = {
  readonly isActive: boolean;
  /** Epoch ms at which an active terminal runs out. */
  readonly expiresAt: number | null;
  /** True once the Terminal is showing its last offer; there is no next one. */
  readonly isFinalOffer: boolean;
};

/** Decoded from a raw Game Coordinator item; independent of where it lives or its price. */
export type ItemBase = {
  readonly id: string;
  readonly name: string;
  readonly marketHashName: string | null;
  readonly imageUrl: string | null;
  readonly rarityColor: string | null;
  readonly rarityName: string | null;
  readonly category: string;
  readonly customName: string | null;
  readonly wear: number | null;
  /** Paint seed for weapon finishes; charm seeds remain on `pattern`. */
  readonly paintSeed?: number | null;
  /** Paint kit id; tells Doppler and Gamma Doppler phases apart, since they share a catalog name. */
  readonly paintIndex?: number | null;
  /** Paint wear bounds from the skin catalog, when the item resolves to a skin. */
  readonly minWear?: number | null;
  readonly maxWear?: number | null;
  readonly wearName: string | null;
  readonly isStatTrak: boolean;
  readonly isSouvenir: boolean;
  readonly stickers: readonly StickerView[];
  readonly charms: readonly CharmView[];
  /** Pattern seed of a loose charm; attached charms carry theirs in `charms`. */
  readonly pattern: number | null;
  /** Highlight reel of a loose souvenir charm. */
  readonly videoUrl: string | null;
  /** Set for Terminals only. */
  readonly terminal: TerminalView | null;
  /** Epoch ms until which the item is trade-locked, if still locked. */
  readonly tradableAfter: number | null;
};

/** An item an active Terminal is offering, with its price in Terminal points. */
export type TerminalOffer = ItemBase & {
  /** What the Terminal charges for the offer, in US cents. */
  readonly purchaseCost: number | null;
  /** Lowest listing in the requested currency, or null when unpriced. */
  readonly price: number | null;
};

export type TerminalOfferResponse = {
  /** Newest first: the first entry is the offer currently on the table. */
  readonly offers: readonly TerminalOffer[];
  readonly isFinalOffer: boolean;
  readonly currency: string;
};

/** One inventory/storage-unit item with its location and market value. */
export type ItemView = ItemBase & {
  /** Lowest listing in the requested currency, or null when unpriced. */
  readonly price: number | null;
  readonly locationId: string;
  readonly locationName: string;
  /** Names of the collections a skin belongs to; empty for anything that is not a skin. */
  readonly collections: readonly string[];
  /** SteamID of the account that holds the item. Location ids are only unique within an account. */
  readonly accountId: string;
  /** The user's own free-text note on this item, or null when there is none. */
  readonly note: string | null;
  /** `steam://` link that opens the item in the game's inspect screen; null when it has nothing to inspect. */
  readonly inspectLink: string | null;
};

export const INVENTORY_LOCATION_ID = "inventory";

export type InventoryResponse = {
  readonly items: readonly ItemView[];
  readonly currency: string;
  readonly priceUpdatedAt: number | null;
};

export type TradeUpOutcome = {
  readonly name: string;
  readonly imageUrl: string | null;
  readonly rarityColor: string | null;
  readonly probability: number;
  readonly float: number | null;
  readonly wearName: string;
  readonly price: number | null;
};

/** Skins of one rarity that can go into a trade-up, cheapest first. */
export type TradeUpCandidatesResponse =
  | { readonly ok: false; readonly reason: string }
  | {
      readonly ok: true;
      readonly rarityId: string;
      readonly inputCount: number;
      readonly candidates: readonly ItemView[];
      readonly currency: string;
    };

export type TradeUpOddsResponse =
  | { readonly ok: false; readonly reason: string }
  | {
      readonly ok: true;
      readonly inputCount: number;
      readonly selected: number;
      readonly averageFloat: number;
      readonly inputCost: number;
      readonly expectedValue: number;
      /** Chance the result is worth more than the inputs cost. */
      readonly chanceToProfit: number;
      readonly outcomes: readonly TradeUpOutcome[];
      readonly currency: string;
    };

export type TradeUpStatTrakFilter = (typeof TRADE_UP_FINDER.statTrakFilters)[number];

export type TradeUpFinderOptions = {
  readonly rarityId: string;
  readonly statTrak: TradeUpStatTrakFilter;
  readonly includeStorage: boolean;
};

export type TradeUpFinderResult = {
  readonly inputIds: readonly string[];
  readonly inputs: readonly ItemView[];
  readonly inputCost: number;
  readonly expectedValue: number;
  readonly profit: number;
  readonly odds: TradeUpOddsResponse;
};

export type TradeUpFinderResponse = {
  readonly results: readonly TradeUpFinderResult[];
  readonly currency: string;
  readonly searched: number;
};
