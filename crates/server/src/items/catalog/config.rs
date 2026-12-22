use std::time::Duration;

/// What to do with a field of an item data record.
#[derive(Clone, Copy, Debug)]
pub(super) enum Field {
    Keep,
    Nested(Fields),
}

pub(super) type Fields = &'static [(&'static str, Field)];

/// The item data fields the server reads, across all catalog files. Everything else
/// (descriptions and the like) is dropped before it is cached. Add a field here before reading it
/// from a catalog record; the list and its order are part of the cache (see
/// [`FIELDS_KEY_PREFIX`]).
pub(super) const FIELDS: Fields = &[
    ("id", Field::Keep),
    ("name", Field::Keep),
    ("def_index", Field::Keep),
    ("image", Field::Keep),
    ("video", Field::Keep),
    ("market_hash_name", Field::Keep),
    ("paint_index", Field::Keep),
    ("phase", Field::Keep),
    ("stattrak", Field::Keep),
    ("souvenir", Field::Keep),
    ("skin_id", Field::Keep),
    ("min_float", Field::Keep),
    ("max_float", Field::Keep),
    ("category", Field::Nested(&[("name", Field::Keep)])),
    (
        "rarity",
        Field::Nested(&[
            ("id", Field::Keep),
            ("name", Field::Keep),
            ("color", Field::Keep),
        ]),
    ),
    ("weapon", Field::Nested(&[("weapon_id", Field::Keep)])),
    ("wear", Field::Nested(&[("name", Field::Keep)])),
    ("tint", Field::Nested(&[("id", Field::Keep)])),
    ("contains", Field::Nested(&[("id", Field::Keep)])),
    (
        "contains_rare",
        Field::Nested(&[
            ("id", Field::Keep),
            ("name", Field::Keep),
            ("image", Field::Keep),
            ("paint_index", Field::Keep),
            ("phase", Field::Keep),
        ]),
    ),
];

/// Cached rows hold only the fields above, so each file records which field list it was cut with.
/// Rows cut with another list are refetched. Rows with no record predate slimming and hold every
/// field.
pub(super) const FIELDS_KEY_PREFIX: &str = "catalog-fields:";

/// How long after loading before old cache rows are rewritten in the current form. The rewrite
/// takes a while, so it waits until the app has started and drawn its first view.
pub(super) const REWRITE_DELAY: Duration = Duration::from_secs(10);

/// Names of the item data files. `storage::config::item_data::FILES` lacks the collections.
pub(super) mod file {
    pub const SKINS: &str = "skins_not_grouped";
    pub const BASES: &str = "base_weapons";
    pub const CRATES: &str = "crates";
    pub const KEYS: &str = "keys";
    pub const TOOLS: &str = "tools";
    pub const AGENTS: &str = "agents";
    pub const COLLECTIBLES: &str = "collectibles";
    pub const STICKERS: &str = "stickers";
    pub const PATCHES: &str = "patches";
    pub const GRAFFITI: &str = "graffiti";
    pub const KEYCHAINS: &str = "keychains";
    pub const HIGHLIGHTS: &str = "highlights";
    pub const MUSIC_KITS: &str = "music_kits";
    pub const COLLECTIONS: &str = "collections";
}

pub(super) mod category {
    pub const UNKNOWN: &str = "Other";
    pub const SKIN: &str = "Skin";
    pub const WEAPON: &str = "Weapon";
    pub const CONTAINER: &str = "Container";
    pub const KEY: &str = "Key";
    pub const TOOL: &str = "Tool";
    pub const AGENT: &str = "Agent";
    pub const COLLECTIBLE: &str = "Collectible";
    pub const STICKER: &str = "Sticker";
    pub const STICKER_SLAB: &str = "Sticker Slab";
    pub const PATCH: &str = "Patch";
    pub const GRAFFITI: &str = "Graffiti";
    pub const CHARM: &str = "Charm";
    pub const SOUVENIR_CHARM: &str = "Souvenir Charm";
    pub const HIGHLIGHT: &str = "Highlight";
    pub const MUSIC_KIT: &str = "Music Kit";
    /// Their unpainted items share the category's skin tier and are listed with a star.
    pub const STARRED: [&str; 2] = ["Knives", "Gloves"];
}

pub(super) mod name_prefix {
    pub const SLAB: &str = "Sticker Slab | ";
    pub const STICKER: &str = "Sticker | ";
    pub const SOUVENIR_CHARM: &str = "Souvenir Charm | ";
    pub const SOUVENIR_PACKAGE: &str = "Souvenir Package";
    /// Vanilla knives and gloves are listed with a star; the base-weapon data omits it.
    pub const STAR: &str = "★ ";
}

pub(super) mod terminal {
    pub const MARKER: &str = "Terminal";
    pub const SEALED: &str = "Sealed ";
    pub const ACTIVE: &str = "Active ";
}

pub(super) const VANILLA_SKIN: &str = "Vanilla";
pub(super) const DEFAULT_MIN_FLOAT: f64 = 0.0;
pub(super) const DEFAULT_MAX_FLOAT: f64 = 1.0;
