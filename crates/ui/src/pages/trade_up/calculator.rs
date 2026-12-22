use super::paths;
use crate::assets::icons;
use crate::components::empty_state::empty_state;
use crate::components::item_action::{ItemAction, ItemContext};
use crate::components::item_inspect::open_inspect;
use crate::components::load_error::load_error;
use crate::components::skeleton::Skeleton;
use crate::components::text::paragraph;
use crate::components::tradeup_inputs::{Candidates, Picks, TradeUpInputs, TradeUpInputsEvent};
use crate::components::tradeup_outcomes::tradeup_outcomes;
use crate::components::tradeup_skeleton::tradeup_skeleton;
use crate::components::tradeup_summary::tradeup_summary;
use crate::platform::open_link;
use crate::state::{AppState, Remote, RemoteData, Route};
use crate::theme::{TypeScale, colors};
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, Entity, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use oi_core::copy::tradeup::{CALCULATOR_EMPTY, FORMULA_NOTE, PICK_PROMPT, select_more};
use oi_core::items::tradeup_types::{
    Refusable, TradeUpCandidatesResponse, TradeUpOdds, TradeUpOddsResponse,
};
use std::rc::Rc;

/// The skins to choose from, and the answer they were made of.
struct Listed {
    answer: Rc<TradeUpCandidatesResponse>,
    candidates: Rc<Candidates>,
}

/// Pick inputs, and see what they can turn into.
pub struct Calculator {
    app: Entity<AppState>,
    rarity: &'static str,
    candidates: Entity<Remote<TradeUpCandidatesResponse>>,
    odds: Entity<Remote<TradeUpOddsResponse>>,
    /// Only while they are of the chosen rarity.
    listed: Option<Listed>,
    /// The ids the user picked, in that order. Some may be gone from the list by now.
    selection: Vec<String>,
    picks: Rc<Picks>,
    /// There while there is something to pick from, so its search starts empty for every rarity.
    inputs: Option<(Entity<TradeUpInputs>, Subscription)>,
    _watches: [Subscription; 3],
}

impl Calculator {
    pub fn new(
        app: Entity<AppState>,
        rarity: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let candidates = cx.new(|cx| Remote::new(app.clone(), cx));
        let odds = cx.new(|cx| Remote::new(app.clone(), cx));
        let watches = [
            cx.observe_in(&app, window, |this, _, window, cx| this.sync(window, cx)),
            cx.observe_in(&candidates, window, |this, _, window, cx| {
                this.show_candidates(window, cx);
            }),
            cx.observe(&odds, |_, _, cx| cx.notify()),
        ];
        let mut calculator = Self {
            app,
            rarity,
            candidates,
            odds,
            listed: None,
            selection: Vec::new(),
            picks: Rc::default(),
            inputs: None,
            _watches: watches,
        };
        calculator.sync(window, cx);
        calculator
    }

    /// Starts over with skins of another rarity. Choosing the same one again only empties the
    /// selection.
    pub fn set_rarity(
        &mut self,
        rarity: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.rarity = rarity;
        self.selection.clear();
        self.sync(window, cx);
    }

    /// Replaces the selection.
    pub fn pick(&mut self, ids: Vec<String>, window: &mut Window, cx: &mut Context<Self>) {
        self.selection = ids;
        self.show_picks(window, cx);
    }

    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let path = paths::candidates(self.rarity, &app.settings().price_query());
        let (path, revision) = (app.scoped_path(&path), app.revision());
        self.candidates
            .update(cx, |candidates, cx| candidates.sync(path, revision, cx));
        self.show_candidates(window, cx);
    }

    fn show_candidates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = match self.candidates.read(cx).data(cx) {
            RemoteData::Ready(answer) => Some(answer),
            RemoteData::Loading | RemoteData::Error { .. } => None,
        };
        // The skins of the rarity before stay in the answer while the new ones load.
        let answer = answer.filter(|answer| match &**answer {
            Refusable::Ready(found) => found.rarity_id == self.rarity,
            Refusable::Refused { .. } => false,
        });
        let known = self.listed.take();
        self.listed = answer.and_then(|answer| {
            let known = known.filter(|known| Rc::ptr_eq(&known.answer, &answer));
            known.or_else(|| match &*answer {
                Refusable::Ready(found) => Some(Listed {
                    candidates: Rc::new(Candidates::from(found)),
                    answer,
                }),
                Refusable::Refused { .. } => None,
            })
        });
        self.show_picks(window, cx);
    }

    /// Works out what of the selection is still there, and asks for its odds.
    fn show_picks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = self.listed.as_ref().map(|listed| &listed.candidates);
        let ids = list.map_or_else(Vec::new, |list| list.available(&self.selection));
        self.picks = list.map_or_else(Rc::default, |list| Rc::new(Picks::new(list, &ids)));
        let app = self.app.read(cx);
        let path = paths::odds(self.rarity, &ids, &app.settings().price_query());
        let path = path.and_then(|path| app.scoped_path(&path));
        let revision = app.revision();
        self.odds
            .update(cx, |odds, cx| odds.sync(path, revision, cx));
        self.show_inputs(window, cx);
        cx.notify();
    }

    fn show_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(listed) = &self.listed else {
            self.inputs = None;
            return;
        };
        let candidates = Rc::clone(&listed.candidates);
        let picks = Rc::clone(&self.picks);
        let app = self.app.clone();
        let currency = SharedString::from(candidates.currency.clone());
        let context = ItemContext {
            currency: currency.clone(),
            threshold: app.read(cx).settings().float_threshold,
            show_location: false,
            account_names: None,
            act: Rc::new(move |action, window, cx| {
                act(&action, &app, currency.clone(), window, cx);
            }),
        };
        if let Some((inputs, _)) = &self.inputs {
            inputs.update(cx, |inputs, cx| inputs.set(candidates, picks, context, cx));
            return;
        }
        let inputs = cx.new(|cx| TradeUpInputs::new(candidates, picks, context, window, cx));
        let watch = cx.subscribe_in(&inputs, window, |this, _, event, window, cx| {
            this.change_selection(event, window, cx);
        });
        self.inputs = Some((inputs, watch));
    }

    fn change_selection(
        &mut self,
        event: &TradeUpInputsEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TradeUpInputsEvent::Toggle(id) => {
                let picked = self.selection.len();
                self.selection.retain(|known| known != id);
                if self.selection.len() == picked {
                    self.selection.push(id.clone());
                }
            }
            TradeUpInputsEvent::AutoFill => {
                if let Some(listed) = &self.listed {
                    self.selection = listed.candidates.cheapest();
                }
            }
            TradeUpInputsEvent::Clear => self.selection.truncate(self.selection.len()),
        }
        self.show_picks(window, cx);
    }

    /// What there is to say about the picks.
    fn verdict(&self, window: &Window, cx: &App) -> Vec<AnyElement> {
        let quiet = |words: &str| {
            let words = paragraph(words.to_owned(), None);
            words.text_color(colors(cx).muted_foreground)
        };
        if self.picks.items.is_empty() {
            return vec![quiet(PICK_PROMPT).into_any_element()];
        }
        match self.odds.read(cx).data(cx) {
            RemoteData::Loading => Vec::new(),
            RemoteData::Error { message, retrying } => {
                let retry = retry(&self.odds);
                vec![load_error(message, retrying, retry, cx).into_any_element()]
            }
            RemoteData::Ready(answer) => match &*answer {
                Refusable::Refused { reason } => vec![quiet(reason).into_any_element()],
                Refusable::Ready(odds) => self.outcomes(odds, window, cx),
            },
        }
    }

    fn outcomes(&self, odds: &TradeUpOdds, window: &Window, cx: &App) -> Vec<AnyElement> {
        let note = |words: String| {
            let words = paragraph(words, None).type_xs();
            words.text_color(colors(cx).muted_foreground)
        };
        let missing = odds.input_count.checked_sub(odds.selected);
        let missing = missing.filter(|missing| *missing > 0);
        let missing = missing.map(|missing| note(select_more(missing as usize)).into_any_element());
        let summary = tradeup_summary(odds, &self.picks.items, cx).into_any_element();
        let table = tradeup_outcomes(odds, window, cx).into_any_element();
        let formula = note(FORMULA_NOTE.to_owned()).into_any_element();
        [Some(summary), missing, Some(table), Some(formula)]
            .into_iter()
            .flatten()
            .collect()
    }
}

/// Does what was pressed inside a skin.
fn act(
    action: &ItemAction,
    app: &Entity<AppState>,
    currency: SharedString,
    window: &mut Window,
    cx: &mut App,
) {
    match action {
        ItemAction::ActivateTerminal(_) | ItemAction::BrowseOffers => {
            app.update(cx, |app, cx| app.open(Route::Terminals, cx));
        }
        ItemAction::Inspect(item) => open_inspect(item.clone(), currency, window, cx),
        // GPUI plays no videos, so the reel opens in the browser.
        ItemAction::PlayHighlight { video_url, .. } => open_link(video_url, cx),
    }
}

/// Asks again for what could not be loaded.
pub fn retry<T: serde::de::DeserializeOwned + 'static>(
    remote: &Entity<Remote<T>>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let remote = remote.clone();
    move |_, _, cx| remote.update(cx, Remote::retry)
}

impl Render for Calculator {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let loading = |window: &mut Window, cx: &App| {
            let skeleton = Skeleton::of(window, cx);
            tradeup_skeleton(skeleton, window, cx).into_any_element()
        };
        if let Some((inputs, _)) = &self.inputs {
            let verdict = self.verdict(window, cx);
            return column(16.0)
                .child(inputs.clone())
                .children(verdict)
                .into_any_element();
        }
        match self.candidates.read(cx).data(cx) {
            RemoteData::Loading => loading(window, cx),
            RemoteData::Error { message, retrying } => {
                load_error(message, retrying, retry(&self.candidates), cx).into_any_element()
            }
            RemoteData::Ready(answer) => match &*answer {
                Refusable::Refused { reason } => {
                    let icon = icons::PACKAGE_SEARCH;
                    empty_state(icon, CALCULATOR_EMPTY, reason.clone(), cx).into_any_element()
                }
                Refusable::Ready(_) => loading(window, cx),
            },
        }
    }
}

/// Parts of the page below each other.
pub fn column(gap: f32) -> Div {
    div().flex().flex_col().gap(px(gap))
}
