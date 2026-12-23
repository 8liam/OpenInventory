strings! {
    ACTIVE = "Active";
    SEALED = "Sealed";
    EXPIRES = "Expires";
    ACTIVATE = "Activate…";
    VIEW_OFFER = "Browse offers";
    OFFER_NOTE = "Read-only. OpenInventory can't buy from a Terminal, so use CS2 to take an offer.";
    OFFER_LOADING = "Asking Steam for the offer…";
    OFFER_EMPTY = "Steam didn't return an offer.";
    CLOSE = "Close";
    NEXT_OFFER = "Next offer…";
    FINAL_OFFER = "Final offer";
    NEXT_TITLE = "Ask for the next offer?";
    NEXT_WARNING = "You can't go back to this offer.";
    NEXT_CHECKBOX = "I understand I can't go back";
    NEXT_CONFIRM = "Show next offer";
    NEXT_WORKING = "Asking Steam…";
    EARLIER_OFFERS = "Earlier offers (seen this session)";
    TERMINAL_PRICE = "Terminal price";
    MARKET_VALUE = "Market value";
    VALUE_EDGE = "Value over price";
    NO_TERMINALS = "You don't own any Terminals.";
    ACTIVE_HEADING = "Active";
    SEALED_HEADING = "Sealed";
    EXPIRES_IN = "Expires in";
    EXPIRES_SOON = "less than 1 hour";
    EXPIRED = "Expired";
    IN_STORAGE = "In a storage unit. Move it to your inventory to activate it.";
    PAGE_TITLE = "Terminals";
    PAGE_DESCRIPTION = "Activate Terminals and browse their offers. OpenInventory can't buy from them.";
    CONFIRM_WARNING = "This is permanent and can't be undone.";
    CONFIRM_CHECKBOX = "I understand this can't be undone";
    CONFIRM_BUTTON = "Activate permanently";
    CANCEL = "Cancel";
    WORKING = "Activating…";
}

pub const NEXT_EFFECTS: [&str; 3] = [
    "The Terminal moves on to its next offer and this one is gone from the table.",
    "The next offer may be better or worse. There is no way to preview it.",
    "Offers run out: once the final offer shows, there are no more to ask for.",
];

pub const CONFIRM_EFFECTS: [&str; 3] = [
    "The sealed Terminal is used up and becomes an active one with an expiry timer.",
    "An active Terminal can't be traded or moved to a storage unit.",
    "If it runs out before you buy from it, you lose it. OpenInventory can't buy from a Terminal for you, so you'd do that in CS2.",
];

pub fn confirm_title(name: &str) -> String {
    format!("Activate {name}?")
}

pub fn confirm_title_for(name: &str, account: &str) -> String {
    format!("Activate {name} on {account}?")
}
