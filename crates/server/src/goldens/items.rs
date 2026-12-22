use serde::Deserialize;
use serde_json::value::RawValue;

use super::*;
use crate::items::inspect_link::build_inspect_link;
use crate::items::views;

#[tokio::test]
async fn every_collected_item_is_written_as_node_wrote_it() {
    let recorded = Recorded::load().await;
    let expected = lines("collected");
    let items: Vec<_> = views(&recorded.accounts).collect();
    assert_eq!(items.len(), expected.len());
    for (item, line) in items.iter().zip(&expected) {
        assert_written(item, line, &item.id);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Described<'a> {
    item: GcItem,
    #[serde(borrow)]
    view: &'a RawValue,
    inspect_link: Option<String>,
}

#[tokio::test]
async fn awkward_items_are_described_and_linked_as_in_node() {
    let recorded = Recorded::load().await;
    let lines = lines("described");
    assert!(lines.len() > 50);
    for line in &lines {
        let Described {
            item,
            view,
            inspect_link,
        } = serde_json::from_str(line).unwrap();
        let described = recorded.catalog.describe(&item, NOW);
        assert_written(&described.view, view.get(), line);
        let link = build_inspect_link(&item, PILE_ACCOUNT);
        assert_eq!(link, inspect_link, "{line}");
    }
}

#[derive(Deserialize)]
struct Listed<'a> {
    name: String,
    #[serde(borrow)]
    look: &'a RawValue,
}

#[tokio::test]
async fn the_catalog_knows_the_same_market_names_and_looks() {
    let recorded = Recorded::load().await;
    let lines = lines("market-items");
    let listed: Vec<Listed<'_>> = lines
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let (unknown, known) = listed.split_last().unwrap();
    assert_eq!(unknown.look.get(), "null");
    assert!(recorded.catalog.market_item(&unknown.name).is_none());
    let names: Vec<&str> = recorded
        .catalog
        .market_hash_names()
        .map(|name| &**name)
        .collect();
    let expected: Vec<&str> = known.iter().map(|listed| listed.name.as_str()).collect();
    assert_eq!(names, expected);
    for Listed { name, look } in known {
        let ours = recorded.catalog.market_item(name).unwrap();
        let theirs: Value = serde_json::from_str(look.get()).unwrap();
        let field = |field: &str| theirs[field].as_str().map(str::to_owned);
        assert_eq!(ours.image_url, field("imageUrl"), "{name}");
        assert_eq!(ours.rarity_color, field("rarityColor"), "{name}");
    }
}
