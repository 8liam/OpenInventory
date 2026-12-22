strings! {
    TITLE = "Trade-up calculator";
    DESCRIPTION = "Pick the skins you would trade up and see what you could get. Read-only.";
    RARITY = "Input rarity";
    INPUTS = "Inputs";
    INPUT_COST = "Input cost";
    AVERAGE_FLOAT = "Normalised avg. float";
    EXPECTED_VALUE = "Expected value";
    EXPECTED_RETURN = "Expected return";
    CHANCE_TO_PROFIT = "Chance to profit";
    OUTCOMES = "Possible outcomes";
    AUTO_FILL = "Pick cheapest";
    CLEAR = "Clear";
    REMOVE = "Click to remove";
    NO_CANDIDATES = "You have no tradable skins of this rarity.";
    /// Headline over the server's reason when the calculator has no skins to offer.
    CALCULATOR_EMPTY = "Nothing to calculate yet";
    PICK_PROMPT = "Pick skins above to see what they can turn into.";
    FORMULA_NOTE = "Each skin gives its collection an equal share of the odds, split across that collection's next-tier skins. Covert skins (5 per trade-up) can turn into a knife or gloves from the same case. Output float is the average input float scaled into each output's range.";
}

pub fn select_more(count: usize) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!(
        "Select {count} more skin{plural} to complete the trade-up; odds shown are for the current picks."
    )
}

/// The short name of a weapon rarity, by its item-schema id.
pub fn rarity_name(rarity_id: &str) -> Option<&'static str> {
    match rarity_id {
        "rarity_common_weapon" => Some("Consumer"),
        "rarity_uncommon_weapon" => Some("Industrial"),
        "rarity_rare_weapon" => Some("Mil-Spec"),
        "rarity_mythical_weapon" => Some("Restricted"),
        "rarity_legendary_weapon" => Some("Classified"),
        "rarity_ancient_weapon" => Some("Covert"),
        _ => None,
    }
}
