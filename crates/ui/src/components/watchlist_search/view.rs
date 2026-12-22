use super::config::{DEBOUNCE, FIELD_WIDTH, LIST_HEIGHT, NOTE_GAP};
use super::query::search_path;
use super::result::{Adding, Found, result_row};
use crate::components::load_error::failure_note;
use crate::components::scrollbar::{Grip, ScrollArea, WIDTH, scrollbar};
use crate::components::text::{named, paragraph};
use crate::components::text_field::{FieldKind, FieldOptions, TextField, TextFieldEvent};
use crate::platform::{Request, decode, host};
use crate::state::{AppState, post_json};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    App, Context, Div, Entity, EventEmitter, FocusHandle, IntoElement, Render, Role, ScrollHandle,
    SharedString, Stateful, Subscription, Task, Window, div, point, prelude::*, px,
};
use oi_core::copy::watchlist as copy;
use oi_core::storage::config::storage_api;
use oi_core::utils::js_text::js_trim;
use oi_core::watchlist::config::{SEARCH_MAX_LENGTH, SEARCH_MIN_LENGTH};
use oi_core::watchlist::types::{WatchlistAddRequest, WatchlistSearchResponse};
use std::collections::HashSet;

/// The server put an item on the list, which it does not push.
pub struct WatchlistAdded;

/// What came of the last search that was answered.
struct Answer {
    path: String,
    outcome: Result<Found, SharedString>,
}

/// The search field and what it found.
pub struct WatchlistSearch {
    app: Entity<AppState>,
    field: Entity<TextField>,
    query: SharedString,
    /// What the query asks for; `None` while it is too short.
    path: Option<String>,
    answer: Option<Answer>,
    /// The request under way or waiting for a pause in the typing. Another one cancels it, so an
    /// answer to an older query never arrives.
    request: Option<Task<()>>,
    /// The names on the list.
    watched: HashSet<String>,
    adding: HashSet<SharedString>,
    /// Shows "Added" from the server's answer until the list was fetched again.
    just_added: HashSet<SharedString>,
    add_error: Option<SharedString>,
    scroll: ScrollHandle,
    grip: Grip,
    /// The result the keyboard is on.
    reached: Option<usize>,
    _watches: [Subscription; 2],
}

impl EventEmitter<WatchlistAdded> for WatchlistSearch {}

impl WatchlistSearch {
    pub fn new(app: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let options = FieldOptions {
            placeholder: copy::SEARCH_PLACEHOLDER.into(),
            kind: FieldKind::Search,
            max_length: Some(SEARCH_MAX_LENGTH),
            ..FieldOptions::new(copy::SEARCH_LABEL)
        };
        let field = cx.new(|cx| TextField::new(options, "", window, cx));
        let watches = [
            // Another currency or marketplace asks again.
            cx.observe(&app, |this, _, cx| this.search(cx)),
            cx.subscribe(&field, |this, _, event, cx| {
                if let TextFieldEvent::Changed(query) = event {
                    this.query = query.clone();
                    this.search(cx);
                    cx.notify();
                }
            }),
        ];
        Self {
            app,
            field,
            query: SharedString::default(),
            path: None,
            answer: None,
            request: None,
            watched: HashSet::new(),
            adding: HashSet::new(),
            just_added: HashSet::new(),
            add_error: None,
            scroll: ScrollHandle::new(),
            grip: Grip::default(),
            reached: None,
            _watches: watches,
        }
    }

    /// The list was fetched again. It takes the place of what was marked as added, so an item that
    /// was added and removed meanwhile does not keep its mark.
    pub fn set_watched(&mut self, watched: HashSet<String>, cx: &mut Context<Self>) {
        self.watched = watched;
        self.just_added.clear();
        cx.notify();
    }

    fn search(&mut self, cx: &mut Context<Self>) {
        let path = search_path(&self.query, self.app.read(cx).settings());
        if path == self.path {
            return;
        }
        self.path.clone_from(&path);
        self.request = path.map(|path| {
            let host = host(cx);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(DEBOUNCE).await;
                let request = Request {
                    path: path.clone(),
                    body: None,
                };
                let answer = host.request(request).await;
                let answer = answer.and_then(|body| decode::<WatchlistSearchResponse>(&body));
                // The page may be gone by now.
                let _ = this.update(cx, |this, cx| {
                    let outcome = answer
                        .map(|response| Found::new(response, cx))
                        .map_err(|error| copy::search_failed(&error.to_string()).into());
                    this.answer = Some(Answer { path, outcome });
                    this.scroll.set_offset(point(px(0.0), px(0.0)));
                    this.reached = None;
                    cx.notify();
                });
            })
        });
        cx.notify();
    }

    fn adding(&self, name: &str) -> Adding {
        if self.watched.contains(name) || self.just_added.contains(name) {
            Adding::Done
        } else if self.adding.contains(name) {
            Adding::Running
        } else {
            Adding::Possible
        }
    }

    pub(super) fn add(&mut self, name: &SharedString, cx: &mut Context<Self>) {
        if self.adding(name) != Adding::Possible {
            return;
        }
        self.adding.insert(name.clone());
        self.add_error = None;
        let settings = self.app.read(cx).settings();
        let request = WatchlistAddRequest {
            market_hash_name: name.to_string(),
            currency: settings.currency.to_string(),
            marketplace: settings.marketplace.to_string(),
        };
        let answer = post_json(storage_api::WATCHLIST_ADD.to_owned(), &request, cx);
        let name = name.clone();
        cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // The page may be gone by now.
            let _ = this.update(cx, |this, cx| {
                this.adding.remove(&name);
                match answer {
                    Ok(()) => {
                        this.just_added.insert(name);
                        cx.emit(WatchlistAdded);
                    }
                    Err(error) => {
                        let error = copy::add_failed(&name, &error.to_string());
                        this.add_error = Some(error.into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// The answer to what is in the field, once it is there.
    fn answer(&self) -> Option<&Result<Found, SharedString>> {
        let answer = self.answer.as_ref()?;
        (self.path.as_ref() == Some(&answer.path)).then_some(&answer.outcome)
    }

    /// How the search is going. A screen reader is told how many results there are, too.
    fn status(&self, cx: &App) -> Stateful<Div> {
        let note = |words: SharedString| {
            paragraph(words, None)
                .mt(NOTE_GAP)
                .type_sm()
                .text_color(colors(cx).muted_foreground)
        };
        let words = match (&self.path, self.answer()) {
            (None, _) if js_trim(&self.query).is_empty() => None,
            (None, _) => Some(copy::search_hint(SEARCH_MIN_LENGTH)),
            (Some(_), None) => Some(copy::SEARCHING.to_owned()),
            (Some(_), Some(Err(_))) => None,
            (Some(_), Some(Ok(found))) => Some(match found.response.results.len() {
                0 => copy::NO_RESULTS.to_owned(),
                count => copy::result_count(count),
            }),
        };
        let words = words.map(SharedString::from);
        // The results show how many they are.
        let shown = words.clone().map(|words| match self.answer() {
            Some(Ok(found)) if !found.response.results.is_empty() => named(&words),
            _ => note(words),
        });
        div()
            .id("search-status")
            .role(Role::Status)
            .when_some(words, |status, words| status.aria_label(words))
            .children(shown)
    }

    fn results(&mut self, window: &Window, cx: &Context<Self>) -> Option<Div> {
        let Some(Ok(found)) = self.answer() else {
            return None;
        };
        if found.response.results.is_empty() {
            return None;
        }
        // A browser scrolls to what Tab reaches; GPUI leaves it out of view.
        let is_keyboard = window.last_input_was_keyboard();
        let focused = |button: &FocusHandle| button.is_focused(window);
        let reached = found.buttons.iter().position(focused);
        if let Some(index) = reached.filter(|_| is_keyboard && reached != self.reached) {
            self.scroll.scroll_to_item(index);
        }
        let border = colors(cx).border;
        let results = found.response.results.iter().zip(&found.buttons);
        let rows: Vec<_> = results
            .enumerate()
            .map(|(index, (item, button))| {
                let adding = self.adding(&item.market_hash_name);
                let currency = &found.response.currency;
                result_row(item, currency, adding, button, window, cx)
                    .when(index > 0, |row| row.border_t_1().border_color(border))
            })
            .collect();
        self.reached = reached;
        let list = div()
            .id("results")
            .role(Role::List)
            .aria_label(copy::RESULTS_LABEL)
            .flex()
            .flex_col()
            .max_h(LIST_HEIGHT)
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows);
        let bar = scrollbar(ScrollArea::Handle(self.scroll.clone()), self.grip.clone());
        // It lies over the edge of the results, as the one of the cards does.
        let bar = div()
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(px(WIDTH))
            .child(bar);
        let frame = div()
            .relative()
            .mt(NOTE_GAP)
            .rounded_md()
            .border_1()
            .border_color(border)
            .bg(colors(cx).card)
            .overflow_hidden();
        Some(frame.child(list).child(bar))
    }
}

impl Render for WatchlistSearch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let results = self.results(window, cx);
        let search_error = self.answer().and_then(|answer| answer.as_ref().err());
        let failure = |id, message: &SharedString| {
            let note = failure_note(id, message.clone(), cx);
            note.mt(NOTE_GAP)
        };
        let field = div()
            .w_full()
            .when(Viewport::of(window).is_small_up(), |field| {
                field.max_w(FIELD_WIDTH)
            })
            .child(self.field.clone());
        div()
            .flex_none()
            .child(field)
            .child(self.status(cx))
            .children(search_error.map(|message| failure("search-error", message)))
            .children(
                self.add_error
                    .as_ref()
                    .map(|message| failure("add-error", message)),
            )
            .children(results)
    }
}
