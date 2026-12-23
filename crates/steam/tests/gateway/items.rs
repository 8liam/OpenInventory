//! What the fake Game Coordinator holds.

use steam_vent_proto_common::protobuf::Message;
use steam_vent_proto_csgo::base_gcmessages::{CSOEconItem, CSOEconItemAttribute};

const STORAGE_UNIT: u32 = 1201;
const TERMINAL: u32 = 7_000;

#[derive(Clone, Default)]
pub struct Item {
    pub id: u64,
    pub def_index: u32,
    pub name: Option<String>,
    /// The storage unit or Terminal it is in.
    pub inside: Option<u64>,
    pub expires: Option<u32>,
    pub points: Option<u32>,
    /// The paint index and the float of a skin.
    pub paint: Option<(u16, f32)>,
}

pub fn unit(id: u64, name: &str) -> Item {
    Item {
        id,
        def_index: STORAGE_UNIT,
        name: Some(name.into()),
        ..Item::default()
    }
}

pub fn loose(id: u64) -> Item {
    Item {
        id,
        def_index: 7,
        ..Item::default()
    }
}

pub fn stored(id: u64, unit: u64) -> Item {
    Item {
        inside: Some(unit),
        ..loose(id)
    }
}

pub fn terminal(id: u64) -> Item {
    Item {
        id,
        def_index: TERMINAL,
        ..Item::default()
    }
}

/// `count` is what a storage unit says it holds.
pub fn encode(item: &Item, count: u32) -> Vec<u8> {
    let attribute = |def_index, value: u32| CSOEconItemAttribute {
        def_index: Some(def_index),
        value_bytes: Some(value.to_le_bytes().to_vec()),
        ..Default::default()
    };
    let mut attributes = Vec::new();
    if item.def_index == STORAGE_UNIT {
        attributes.push(attribute(270, count));
    }
    if let Some(inside) = item.inside {
        attributes.push(attribute(272, inside as u32));
        attributes.push(attribute(273, (inside >> 32) as u32));
    }
    attributes.extend(item.expires.map(|time| attribute(183, time)));
    attributes.extend(item.points.map(|points| attribute(169, points)));
    if let Some((index, wear)) = item.paint {
        attributes.push(attribute(6, f32::from(index).to_bits()));
        attributes.push(attribute(8, wear.to_bits()));
    }
    let message = CSOEconItem {
        id: Some(item.id),
        def_index: Some(item.def_index),
        custom_name: item.name.clone(),
        attribute: attributes,
        ..Default::default()
    };
    message.write_to_bytes().unwrap()
}
