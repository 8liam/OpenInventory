//! Frames that steam-user, steam-session and globaloffensive sent, from
//! `scripts/goldens/record-steam.ts`.
#![allow(
    dead_code,
    reason = "two test programs share this, and each uses a part of it"
)]

use std::sync::LazyLock;

use oi_steam::RefreshToken;
use serde::Deserialize;

use crate::fake_steam::Frame;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recorded {
    pub steam_id: String,
    pub session_id: i32,
    pub refresh_token: String,
    pub access_token: String,
    pub cookies: Vec<String>,
    frames: Vec<Sample>,
}

#[derive(Deserialize)]
struct Sample {
    name: String,
    hex: String,
}

#[derive(Deserialize)]
pub struct Item {
    pub name: String,
    hex: String,
    pub json: String,
}

pub static RECORDED: LazyLock<Recorded> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../fixtures/golden/steam/frames.json"
    ))
    .unwrap()
});

pub static ITEMS: LazyLock<Vec<Item>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../fixtures/golden/steam/items.json")).unwrap()
});

fn from_hex(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
        .collect()
}

impl Item {
    pub fn bytes(&self) -> Vec<u8> {
        from_hex(&self.hex)
    }
}

pub fn item(name: &str) -> &'static Item {
    ITEMS.iter().find(|item| item.name == name).unwrap()
}

pub fn frame(name: &str) -> Frame {
    let sample = RECORDED
        .frames
        .iter()
        .find(|frame| frame.name == name)
        .unwrap();
    Frame::parse(&from_hex(&sample.hex))
}

pub fn refresh_token() -> RefreshToken {
    RefreshToken::parse(RECORDED.refresh_token.clone()).unwrap()
}
