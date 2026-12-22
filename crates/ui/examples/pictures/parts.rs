//! The shared parts by themselves. React has no page of them, so these have no reference.

use crate::harness::Stage;
use crate::harness::gallery::Gallery;
use oi_core::theme::ResolvedScheme;
use std::time::Duration;

pub struct Part {
    name: &'static str,
    prepare: fn(&mut Stage<Gallery>),
}

const TOOLTIP_DELAY: Duration = Duration::from_millis(400);

const PARTS: [Part; 5] = [
    Part {
        name: "all",
        prepare: |stage| {
            stage.click("Search items field");
            stage.type_text("karambit");
            stage.press("shift-left shift-left");
            stage.update(|gallery, _, cx| {
                gallery.name.update(cx, |name, cx| {
                    name.set_error(Some("This name is taken".into()), cx);
                });
            });
        },
    },
    Part {
        name: "select",
        prepare: |stage| stage.click("Sort by"),
    },
    Part {
        name: "select-search",
        prepare: |stage| {
            stage.click("Case");
            stage.type_text("a");
        },
    },
    Part {
        name: "tooltip",
        prepare: |stage| {
            let place = stage.at("S").center();
            stage.hover(place);
            stage.wait(TOOLTIP_DELAY);
        },
    },
    Part {
        name: "danger-dialog",
        prepare: |stage| {
            stage.click("Delete");
            stage.press("tab");
            stage.strike("space");
        },
    },
];

/// One picture of the parts.
pub struct PartShot {
    pub name: String,
    pub scheme: ResolvedScheme,
    pub prepare: fn(&mut Stage<Gallery>),
}

pub fn part_shots() -> impl Iterator<Item = PartShot> {
    PARTS.iter().flat_map(|part| {
        [ResolvedScheme::Light, ResolvedScheme::Dark].map(|scheme| {
            let theme = match scheme {
                ResolvedScheme::Light => "light",
                ResolvedScheme::Dark => "dark",
            };
            PartShot {
                name: format!("{}.{theme}", part.name),
                scheme,
                prepare: part.prepare,
            }
        })
    })
}
