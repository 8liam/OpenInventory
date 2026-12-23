//! Every shared part once, for the tests and for a picture of them.

use super::Stage;
use futures::channel::oneshot;
use gpui::{
    Context, Div, Entity, IntoElement, Render, SharedString, Subscription, TestAppContext, Window,
    div, prelude::*, px,
};
use oi_core::theme::ResolvedScheme;
use oi_ui::assets::icons;
use oi_ui::components::button::button;
use oi_ui::components::checkbox::{Checked, checkbox};
use oi_ui::components::chip::{Chip, ChipTone, chip_row};
use oi_ui::components::dialog::{Confirmation, DialogOptions, confirm_danger, open_dialog};
use oi_ui::components::empty_state::{empty_state, filtered_empty};
use oi_ui::components::segmented::{Segment, Segmented, SegmentedLook};
use oi_ui::components::select::{Select, SelectOption};
use oi_ui::components::text::text;
use oi_ui::components::text_field::{
    FieldKind, FieldLook, FieldOptions, TextField, TextFieldEvent,
};
use oi_ui::components::tooltip::Tooltip;

pub const WINDOW: (f32, f32) = (720.0, 900.0);
pub const NAME_LENGTH: usize = 8;
pub const STICKER: &str = "Sticker | Crown (Foil)";
/// More than seven, so the list has a search field.
pub const CASES: [&str; 9] = [
    "Bravo",
    "Breakout",
    "Chroma",
    "Clutch",
    "Danger Zone",
    "Fracture",
    "Gamma",
    "Horizon",
    "Kilowatt",
];

pub type Outcome = Result<(), SharedString>;

pub struct Gallery {
    /// What the parts told the page, in order.
    pub log: Vec<String>,
    pub name: Entity<TextField>,
    pub search: Entity<TextField>,
    pub amount: Entity<TextField>,
    pub code: Entity<TextField>,
    pub sort: &'static str,
    pub case: usize,
    pub scheme: &'static str,
    pub tab: &'static str,
    pub view: &'static str,
    pub removing: bool,
    pub disabled: bool,
    /// Ends the work that was confirmed last.
    pub finish: Option<oneshot::Sender<Outcome>>,
    _watches: Vec<Subscription>,
}

impl Gallery {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut field = |options: FieldOptions, text: &'static str| {
            cx.new(|cx| TextField::new(options, text, window, cx))
        };
        let name = field(
            FieldOptions {
                placeholder: "Unit name".into(),
                look: FieldLook::Inline(px(28.0)),
                max_length: Some(NAME_LENGTH),
                ..FieldOptions::new("Name")
            },
            "",
        );
        let search = field(
            FieldOptions {
                placeholder: "Search items".into(),
                kind: FieldKind::Search,
                ..FieldOptions::new("Search items field")
            },
            "",
        );
        let amount = field(
            FieldOptions {
                kind: FieldKind::Number,
                ..FieldOptions::new("Amount")
            },
            "",
        );
        let code = field(
            FieldOptions {
                kind: FieldKind::Hidden,
                ..FieldOptions::new("Code")
            },
            "hunter2",
        );
        let watches = [&name, &search, &amount, &code].map(|field| {
            cx.subscribe(field, |this, _, event, _| {
                this.log.push(match event {
                    TextFieldEvent::Changed(text) => format!("changed {text}"),
                    TextFieldEvent::Submitted => "submitted".to_owned(),
                });
            })
        });
        Self {
            log: Vec::new(),
            name,
            search,
            amount,
            code,
            sort: "price",
            case: 0,
            scheme: "system",
            tab: "Type",
            view: "list",
            removing: false,
            disabled: false,
            finish: None,
            _watches: watches.into(),
        }
    }

    pub fn stage(cx: &mut TestAppContext) -> Stage<Self> {
        Stage::new(WINDOW, ResolvedScheme::Light, cx, Self::new)
    }

    fn selects(&self, cx: &mut Context<Self>) -> Div {
        let sorts = vec![
            SelectOption {
                detail: Some("128".into()),
                ..SelectOption::new("price", "Price, highest first")
            },
            SelectOption {
                disabled: true,
                hint: Some("No floats in view".into()),
                ..SelectOption::new("float", "Float")
            },
            SelectOption::new("name", "Item name"),
        ];
        let sort = Select::new(
            "sort",
            "Sort by",
            sorts,
            self.sort,
            cx.listener(|this, sort: &&str, _, cx| {
                this.sort = sort;
                this.log.push(format!("sort {sort}"));
                cx.notify();
            }),
        );
        let cases: Vec<_> = CASES
            .into_iter()
            .enumerate()
            .map(|(index, case)| SelectOption::new(index, case))
            .collect();
        let case = Select::new(
            "case",
            "Case",
            cases,
            self.case,
            cx.listener(|this, case: &usize, _, cx| {
                this.case = *case;
                cx.notify();
            }),
        );
        row()
            .child(cell().child(sort.disabled(self.disabled)))
            .child(cell().child(case))
    }

    fn segments(&self, cx: &mut Context<Self>) -> Div {
        let schemes = [("light", "Light"), ("dark", "Dark"), ("system", "System")];
        let schemes = schemes.map(|(value, label)| Segment::new(value, label));
        let scheme = Segmented::new("scheme", "Colour scheme", schemes, self.scheme);
        let tabs = ["Type", "Rarity", "Wear"].map(|label| Segment::new(label, label));
        let tabs = Segmented::new("tabs", "Breakdown", tabs, self.tab).look(SegmentedLook::Tabs);
        let views = [("list", "List", icons::LIST), ("grid", "Grid", icons::GRID)];
        let views = views.map(|(value, label, icon)| Segment::icon(value, label, icon));
        let view = Segmented::new("view", "View", views, self.view);
        row()
            .child(scheme.on_change(cx.listener(|this, scheme: &&str, _, cx| {
                this.scheme = scheme;
                this.log.push(format!("scheme {scheme}"));
                cx.notify();
            })))
            .child(tabs.on_change(cx.listener(|this, tab: &&str, _, cx| {
                this.tab = tab;
                cx.notify();
            })))
            .child(view.on_change(cx.listener(|this, view: &&str, _, cx| {
                this.view = view;
                cx.notify();
            })))
    }

    fn chips(&self, cx: &mut Context<Self>) -> Div {
        let note = |what: &'static str| {
            cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, _, _| {
                this.log.push(what.to_owned());
            })
        };
        chip_row([
            Chip::new("float", "0.0123"),
            Chip::new("pattern", "Pattern 661").tone(ChipTone::Accent),
            Chip::new("note", "Note")
                .icon(icons::CHECK)
                .on_click("Edit note", note("note")),
            Chip::new("synced", "Synced").tone(ChipTone::Success),
            Chip::new("tag", "Old price")
                .tone(ChipTone::Warning)
                .removing(self.removing)
                .on_remove("Remove tag", note("removed")),
        ])
    }

    fn marks(&self, cx: &mut Context<Self>) -> Div {
        let sticker = Tooltip::new("sticker", STICKER)
            .image("https://pictures.test/crown.png")
            .detail("Slot 2")
            .child(div().size(px(24.0)).child(text("S")));
        let boxes = [
            ("ticked", Checked::Yes),
            ("unticked", Checked::No),
            ("half", Checked::Some),
        ];
        let boxes = boxes.map(|(name, state)| checkbox(name, state, name, |_, _, _| {}, cx));
        let delete = button("delete", "Delete", false, cx)
            .child(text("Delete"))
            .on_click(cx.listener(|_, _, window, cx| ask(window, cx)));
        let details = button("details", "Details", false, cx)
            .child(text("Details"))
            .on_click(|_, window, cx| show_details(window, cx));
        row()
            .items_center()
            .child(sticker)
            .children(boxes)
            .child(delete)
            .child(details)
    }
}

fn row() -> Div {
    div().flex().flex_none().gap(px(12.0))
}

fn cell() -> Div {
    div().flex_1().min_w(px(0.0))
}

pub fn confirmation() -> Confirmation {
    Confirmation {
        title: "Delete all history?".into(),
        warning: "This cannot be undone.".into(),
        effects: vec!["Prices are kept.".into(), "Charts start again.".into()],
        acknowledgement: "I understand".into(),
        confirm: "Delete history".into(),
        working: "Deleting".into(),
        cancel: "Keep it".into(),
    }
}

/// Opens the dialog that confirms. What it does waits for the gallery's `finish`.
fn ask(window: &mut Window, cx: &mut Context<Gallery>) {
    let gallery = cx.entity();
    confirm_danger(confirmation(), window, cx, move |_, cx| {
        let (finish, finished) = oneshot::channel();
        gallery.update(cx, |gallery, _| {
            gallery.log.push("confirmed".to_owned());
            gallery.finish = Some(finish);
        });
        cx.spawn(async move |_| finished.await.unwrap())
    });
}

/// A dialog that only shows something, with a list and a way to the next dialog.
struct Details {
    grade: &'static str,
}

impl Render for Details {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let grades = ["Low", "High"].map(|grade| SelectOption::new(grade, grade));
        let grade = Select::new(
            "grade",
            "Grade",
            grades,
            self.grade,
            cx.listener(|this, grade: &&str, _, cx| {
                this.grade = grade;
                cx.notify();
            }),
        );
        let more = button("more", "More", false, cx)
            .child(text("More"))
            .on_click(|_, window, cx| {
                confirm_danger(confirmation(), window, cx, |_, _| gpui::Task::ready(Ok(())));
            });
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .p(px(20.0))
            .child(text("Details of the item"))
            .child(grade)
            .child(row().child(more))
    }
}

fn show_details(window: &mut Window, cx: &mut gpui::App) {
    let options = DialogOptions {
        backdrop_closes: true,
        ..DialogOptions::new("Item", px(320.0))
    };
    open_dialog(options, window, cx, |_, _| Details { grade: "Low" });
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let clear = cx.listener(|this, _, _, _| this.log.push("cleared".to_owned()));
        div()
            .flex()
            .flex_col()
            .size_full()
            .gap(px(16.0))
            .p(px(24.0))
            // Room above the first tooltip.
            .pt(px(120.0))
            .child(self.marks(cx))
            .child(
                row()
                    .child(cell().child(self.name.clone()))
                    .child(cell().child(self.search.clone())),
            )
            .child(
                row()
                    .child(cell().child(self.amount.clone()))
                    .child(cell().child(self.code.clone())),
            )
            .child(self.selects(cx))
            .child(self.segments(cx))
            .child(self.chips(cx))
            .child(empty_state(
                icons::PACKAGE_OPEN,
                "No trades yet",
                "They show here after the next sync.",
                cx,
            ))
            .child(filtered_empty(
                "No items match",
                "Every item is hidden by the filters.",
                "Clear filters",
                clear,
                cx,
            ))
    }
}
