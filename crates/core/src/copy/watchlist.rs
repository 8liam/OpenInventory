strings! {
    PAGE_TITLE = "Watchlist";
    PAGE_DESCRIPTION = "Market items you want to keep an eye on, owned or not.";
    SEARCH_LABEL = "Search market items";
    SEARCH_PLACEHOLDER = "Search market items to watch";
    SEARCHING = "Searching";
    NO_RESULTS = "No market items match that search.";
    RESULTS_LABEL = "Search results";
    ADD = "Add";
    ADDING = "Adding";
    ADDED = "Added";
    REMOVE = "Remove";
    NO_PRICE = "No price";
    CHANGE_UNKNOWN = "No price was recorded when this item was added.";
    CHANGE_NO_PRICE = "The price feed has no current price to compare.";
    SORT_LABEL = "Sort";
    EMPTY_TITLE = "Nothing on your watchlist yet";
    EMPTY_BODY = "Search for a market item above and add it to track its price.";
}

pub fn search_hint(min: usize) -> String {
    format!("Type at least {min} characters to search.")
}

pub fn add_aria(name: &str) -> String {
    format!("Add {name} to the watchlist")
}

pub fn added_aria(name: &str) -> String {
    format!("{name} is on the watchlist")
}

pub fn result_count(count: usize) -> String {
    let noun = if count == 1 { "result" } else { "results" };
    format!("{count} {noun}")
}

pub fn remove_aria(name: &str) -> String {
    format!("Remove {name} from the watchlist")
}

pub mod columns {
    strings! {
        ITEM = "Item";
        PRICE = "Price";
        CHANGE = "Change since added";
        OWNED = "Owned";
        ACTIONS = "Actions";
    }
}

pub fn change_other_scope(currency: &str, marketplace: &str) -> String {
    format!("Added while pricing in {currency} on {marketplace}. Switch back to see the change.")
}

pub mod sort_options {
    strings! {
        PRICE_DESC = "Price, high to low";
        PRICE_ASC = "Price, low to high";
        CHANGE_DESC = "Biggest gain";
        CHANGE_ASC = "Biggest drop";
    }
}

pub fn remove_failed(name: &str, reason: &str) -> String {
    format!("Couldn't remove {name}. {reason}")
}

pub fn add_failed(name: &str, reason: &str) -> String {
    format!("Couldn't add {name}. {reason}")
}

pub fn search_failed(reason: &str) -> String {
    format!("Search failed. {reason}")
}
