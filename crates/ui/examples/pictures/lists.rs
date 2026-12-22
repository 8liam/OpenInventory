//! The item lists where React's Items page has them. The page around them is not there yet, so only
//! that part of its picture is compared.

use crate::harness::lists::Lists;
use crate::harness::{MAIN, Stage};
use crate::report::Part;
use crate::studio::{Studio, picture};
use gpui::{Edges, Modifiers, px};
use image::RgbaImage;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::theme::ResolvedScheme;
use std::error::Error;

pub struct ListState {
    /// The reference's state.
    pub name: &'static str,
    view: ItemViewMode,
    account: &'static str,
    places: &'static [Place],
    prepare: fn(&mut Stage<Lists>),
}

/// The window, and where the reference's list is in it.
struct Place {
    width: u16,
    height: u16,
    left: u16,
    top: u16,
    right_margin: u16,
    bottom_margin: u16,
}

const WIDE: Place = Place {
    width: 1440,
    height: 900,
    left: 248,
    top: 134,
    right_margin: 24,
    bottom_margin: 24,
};
/// The page's controls take two lines here.
const MEDIUM: Place = Place {
    width: 1024,
    height: 768,
    left: 248,
    top: 174,
    right_margin: 24,
    bottom_margin: 24,
};
/// The menu for the account makes the controls of all accounts take one line more.
const WIDE_ALL: Place = Place { top: 174, ..WIDE };
const NARROW_ALL: Place = Place { top: 381, ..NARROW };
/// The navigation is below the list.
const NARROW: Place = Place {
    width: 390,
    height: 844,
    left: 16,
    top: 337,
    right_margin: 16,
    bottom_margin: 69,
};

const BASE: ListState = ListState {
    name: "",
    view: ItemViewMode::List,
    account: MAIN,
    places: &[WIDE],
    prepare: |_| {},
};

const EVERY_PLACE: &[Place] = &[WIDE, MEDIUM, NARROW];
const ROW_HEIGHT: f32 = 64.0;

pub const LISTS: [ListState; 8] = [
    ListState {
        name: "items-list",
        places: EVERY_PLACE,
        ..BASE
    },
    ListState {
        name: "items-all",
        account: ALL_ACCOUNTS,
        places: &[WIDE_ALL, MEDIUM, NARROW_ALL],
        ..BASE
    },
    ListState {
        name: "items-highlight-reasons",
        prepare: |stage| {
            stage.filter(|filter| filter.query = "Case Hardened".to_owned());
            stage.click("Highlights for AK-47 | Case Hardened (Field-Tested): 1 reason");
        },
        ..BASE
    },
    ListState {
        name: "items-selection",
        prepare: |stage| {
            stage.click("Titan (Holo) | Katowice 2014");
            // The row before the Dragon Lore's is the third.
            let mut third = stage.at("Dragon Lore (Factory New)").center();
            third.y -= px(ROW_HEIGHT);
            stage.cx.simulate_click(third, Modifiers::shift());
            stage.settle();
        },
        ..BASE
    },
    ListState {
        name: "items-selection-confirm",
        places: &[WIDE, NARROW],
        prepare: |stage| {
            stage.filter(|filter| filter.query = "Elite Build".to_owned());
            stage.click("Elite Build (Factory New)");
            let unit = stage.update(|lists, _, _| {
                let mut units = lists.units.iter();
                let unit = units.find(|unit| unit.name == "Play skins").unwrap();
                format!("{} ({}/1000)", unit.name, unit.item_count)
            });
            stage.click("Choose destination");
            stage.click(&unit);
            stage.click("Move");
        },
        ..BASE
    },
    ListState {
        name: "items-grid",
        view: ItemViewMode::Grid,
        places: EVERY_PLACE,
        ..BASE
    },
    ListState {
        name: "items-grid-all",
        view: ItemViewMode::Grid,
        account: ALL_ACCOUNTS,
        places: &[WIDE_ALL],
        ..BASE
    },
    ListState {
        name: "items-grid-selection",
        view: ItemViewMode::Grid,
        prepare: |stage| stage.click("Select all"),
        ..BASE
    },
];

pub struct ListShot<'a> {
    list: &'a ListState,
    place: &'a Place,
    scheme: ResolvedScheme,
}

impl ListState {
    pub fn shots(&self) -> impl Iterator<Item = ListShot<'_>> {
        self.places.iter().flat_map(move |place| {
            [ResolvedScheme::Light, ResolvedScheme::Dark].map(|scheme| ListShot {
                list: self,
                place,
                scheme,
            })
        })
    }
}

impl ListShot<'_> {
    pub fn name(&self) -> String {
        let theme = match self.scheme {
            ResolvedScheme::Light => "light",
            ResolvedScheme::Dark => "dark",
        };
        format!("{}.{}.{theme}", self.list.name, self.place.width)
    }

    pub fn part(&self) -> Part {
        let place = self.place;
        Part {
            left: place.left.into(),
            top: place.top.into(),
            right: (place.width - place.right_margin).into(),
            bottom: (place.height - place.bottom_margin).into(),
        }
    }

    pub fn shoot(&self, studio: &Studio) -> Result<RgbaImage, Box<dyn Error>> {
        let place = self.place;
        let length = |length: u16| px(length.into());
        let margin = Edges {
            top: length(place.top),
            right: length(place.right_margin),
            bottom: length(place.bottom_margin),
            left: length(place.left),
        };
        let view = self.list.view;
        let window = (place.width.into(), place.height.into());
        let mut cx = studio.context();
        let mut stage = Stage::new(window, self.scheme, &mut cx, move |_, cx| {
            let mut lists = Lists::new(&[], view, cx);
            lists.margin = margin;
            lists
        });
        stage.cx.simulate_scale_factor_change(1.0);
        stage.show_account(self.list.account);
        (self.list.prepare)(&mut stage);
        picture(&mut stage)
    }
}
