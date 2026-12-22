pub const ITEM_HEADERS: [&str; 15] = [
    "Asset ID",
    "Item",
    "Custom name",
    "Category",
    "Rarity",
    "Wear",
    "Wear name",
    "StatTrak",
    "Souvenir",
    "Stickers",
    "Charms",
    "Pattern",
    "Location",
    "Price",
    "Currency",
];
pub const HISTORY_HEADERS: [&str; 5] = [
    "Date",
    "Total value",
    "Inventory value",
    "Storage value",
    "Currency",
];
pub const FILENAME: &str = "openinventory-items";
/// Length of the YYYY-MM-DD prefix of an ISO timestamp, used in the file name.
pub const DATE_LENGTH: usize = 10;
/// Lets Excel detect UTF-8 (item names carry ™ and ★).
pub const BYTE_ORDER_MARK: &str = "\u{FEFF}";
pub const LINE_BREAK: &str = "\r\n";
/// Joins stickers or charms inside one cell.
pub const LIST_SEPARATOR: &str = "; ";
/// Leading characters that make a spreadsheet run a cell as a formula.
pub const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];
/// Prefixed to text a spreadsheet would run as a formula (CSV injection).
pub const FORMULA_ESCAPE: &str = "'";
