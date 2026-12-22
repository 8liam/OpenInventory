/** Which public records the slimmed catalog keeps. Everything else in the feeds is dropped. */
export const CATALOG_FILES = [
  "skins_not_grouped",
  "base_weapons",
  "crates",
  "keys",
  "tools",
  "agents",
  "collectibles",
  "stickers",
  "patches",
  "graffiti",
  "keychains",
  "highlights",
  "music_kits",
  "collections",
] as const;

export const PRICE_FEEDS = [
  "exchange_rates",
  "skinport",
  "steam",
  "buff163",
  "csfloat",
  "csmoney",
  "youpin",
  "lisskins",
] as const;

/** Every skin of these collections is kept, in every wear and variant. */
export const COLLECTIONS = ["The Chroma 2 Collection", "The Cobblestone Collection"] as const;

/** Extra finishes, without wear, StatTrak or Souvenir. */
export const SKINS = [
  "AK-47 | Redline",
  "AK-47 | Case Hardened",
  "AK-47 | Leet Museo",
  "AK-47 | The Oligarch",
  "AWP | Asiimov",
  "AWP | Ice Coaled",
  "AWP | Lightning Strike",
  "Dual Berettas | Sweet Little Angels",
  "Glock-18 | Mirror Mosaic",
  "M4A4 | Howl",
  "M4A4 | Neo-Noir",
  "MP9 | Broken Record",
  "★ Bayonet | Marble Fade",
  "★ Butterfly Knife | Gamma Doppler",
  "★ Hand Wraps | Overprint",
  "★ Karambit",
  "★ Karambit | Doppler",
  "★ Karambit | Fade",
  "★ Karambit | Tiger Tooth",
  "★ Moto Gloves | Polygon",
  "★ Specialist Gloves | Chocolate Chesterfield",
] as const;

export const CRATES = [
  "CS:GO Weapon Case",
  "Chroma 2 Case",
  "Clutch Case",
  "Operation Riptide Case",
  "Gift Package",
  "EMS Katowice 2014 Legends",
  "ESL One Cologne 2014 Cobblestone Souvenir Package",
  "Sealed Genesis Terminal",
  "Sealed Dead Hand Terminal",
] as const;

export const KEYS = ["CS:GO Case Key", "Chroma 2 Case Key"] as const;
export const COLLECTIBLES = ["5 Year Veteran Coin", "10 Year Birthday Coin"] as const;
export const AGENT_COUNT = 5;
export const PATCH_COUNT = 4;
export const KEYCHAIN_IDS = ["1", "7", "11", "29", "51"] as const;
export const HIGHLIGHT_IDS = ["1", "2", "3"] as const;
/** StatTrak kits share a def_index with the plain kit, so the later record wins a lookup. */
export const MUSIC_KIT_IDS = ["1", "3", "4"] as const;
/** An untinted design and two designs with several tints. */
export const GRAFFITI_KITS = ["1653", "1697", "1698"] as const;
export const GRAFFITI_TINTS_KEPT = 4;

export const STICKERS = [
  "Sticker | Shooter",
  "Sticker | Crown (Foil)",
  "Sticker | Howling Dawn",
  "Sticker | Titan (Holo) | Katowice 2014",
  "Sticker | iBUYPOWER (Holo) | Katowice 2014",
  "Sticker | Titan | Katowice 2014",
  "Sticker | Natus Vincere | Katowice 2014",
  "Sticker | Natus Vincere (Foil) | Katowice 2014",
  "Sticker | Fnatic (Holo) | Katowice 2014",
  "Sticker | Gaimin Gladiators (Gold, Ranked) | Cologne 2026",
  "Sticker | Gaimin Gladiators (Holo, Ranked) | Cologne 2026",
  "Sticker | Headhunter (Foil)",
  "Sticker | Flammable (Foil)",
  "Sticker | Welcome to the Clutch",
] as const;

/** Taken out of every price feed, so the UI's unpriced paths are always exercised. */
export const UNPRICED = [
  "P250 | Valence (Field-Tested)",
  "Charm | Hot Howl",
  "Sticker | Headhunter (Foil)",
  "Sealed Dead Hand Terminal",
  "★ Moto Gloves | Polygon (Field-Tested)",
] as const;

/** Economy image paths are 300 characters of hash; the fixture keeps this many of a digest instead. */
export const IMAGE_ID_LENGTH = 20;
