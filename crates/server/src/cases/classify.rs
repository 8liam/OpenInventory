use oi_core::cases::types::OpeningKind;

use super::config::{
    COLLECTION_PACKAGE_NAME, GOLD_COLOR, SOUVENIR_NAME, STAR, TRADE_UP_INPUT_COUNTS, event_text,
    item_type,
};
use super::types::{EventKind, HistoryEvent, HistoryItem};

impl HistoryItem {
    pub(super) fn has_type(&self, kind: &str) -> bool {
        self.kind.as_deref() == Some(kind)
    }

    fn is_weapon(&self) -> bool {
        let Some(kind) = self.kind.as_deref() else {
            return false;
        };
        match kind {
            item_type::GLOVES | item_type::KNIFE => true,
            item_type::WEAPON_CASE | item_type::STICKER_TOOL => false,
            _ => kind.starts_with(item_type::WEAPON_PREFIX),
        }
    }

    /// A knife or glove: the top-tier drop. Steam's rarity colour or ★ naming varies, so the type
    /// tag decides first.
    pub(super) fn is_gold(&self) -> bool {
        self.has_type(item_type::KNIFE)
            || self.has_type(item_type::GLOVES)
            || (self.color.as_deref() == Some(GOLD_COLOR) && self.name.contains(STAR))
    }
}

/// What an inventory-history event represents, judged from its wording and items.
pub(super) fn classify_event(event: &HistoryEvent) -> EventKind {
    let reward = event.gained.first();
    if event.description.contains(event_text::UNLOCKED) {
        return reward.and_then(|reward| classify_opening(event, reward));
    }
    if event.description.contains(event_text::CRAFTED)
        && TRADE_UP_INPUT_COUNTS.contains(&event.lost.len())
        && event.gained.len() == 1
    {
        return Some(OpeningKind::TradeUp);
    }
    let dropped = event_text::DROPS
        .iter()
        .any(|text| event.description.contains(text));
    (dropped && reward.is_some()).then_some(OpeningKind::Drop)
}

fn classify_opening(event: &HistoryEvent, reward: &HistoryItem) -> EventKind {
    let opened_case = event.lost.iter().any(|item| {
        item.has_type(item_type::WEAPON_CASE) && !item.name.contains(COLLECTION_PACKAGE_NAME)
    });
    if reward.is_weapon() && opened_case {
        return Some(if reward.name.contains(SOUVENIR_NAME) {
            OpeningKind::Souvenir
        } else {
            OpeningKind::Case
        });
    }
    reward
        .has_type(item_type::STICKER_TOOL)
        .then_some(OpeningKind::Capsule)
}
