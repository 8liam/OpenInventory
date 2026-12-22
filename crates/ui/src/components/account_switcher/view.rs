use super::config::{
    CHECK_SIZE, GAP, HEADER_SIDE, ICON_SIZE, LIST_WIDTH, MAX_LIST_HEIGHT, NOT_PORTED, SIDEBAR_SIDE,
    WINDOW_MARGIN, keys,
};
use super::options::{Choice, Entry, entries};
use crate::assets::icons;
use crate::components::button::pressable;
use crate::components::icon::icon;
use crate::components::status_dot::status_dot;
use crate::components::text::truncated;
use crate::state::{AppState, Scope};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    Anchor, App, Context, Div, Entity, FocusHandle, FontWeight, IntoElement, KeyDownEvent, Render,
    Role, Stateful, Subscription, Window, anchored, deferred, div, prelude::*, px,
};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::copy::accounts::{ADD, SWITCHER_LABEL};

/// The account in view, and the list that changes it.
pub struct AccountSwitcher {
    app: Entity<AppState>,
    /// Which entry the keyboard or the pointer is on, while the list is open.
    active: Option<usize>,
    list_focus: FocusHandle,
    _watch: Subscription,
}

impl AccountSwitcher {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        Self {
            _watch: cx.observe(&app, |_, _, cx| cx.notify()),
            app,
            active: None,
            list_focus: cx.focus_handle(),
        }
    }

    fn entries(&self, cx: &App) -> Vec<Entry> {
        entries(self.app.read(cx).accounts())
    }

    /// Which entry is in view now.
    fn current(&self, entries: &[Entry], cx: &App) -> Option<usize> {
        let shown = Choice::Show(match self.app.read(cx).scope()? {
            Scope::All => ALL_ACCOUNTS.to_owned(),
            Scope::One(id) => id,
        });
        entries.iter().position(|entry| entry.choice == shown)
    }

    fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.active = match self.active {
            Some(_) => None,
            None => {
                window.focus(&self.list_focus, cx);
                Some(self.current(&self.entries(cx), cx).unwrap_or(0))
            }
        };
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.active = None;
        cx.notify();
    }

    fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(Choice::Show(id)) = self.entries(cx).get(index).map(|entry| &entry.choice) {
            self.app.update(cx, |app, cx| app.select_account(id, cx));
        }
        self.close(cx);
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(active) = self.active else {
            return;
        };
        let last = self.entries(cx).len().saturating_sub(1);
        let key = event.keystroke.key.as_str();
        let next = match key {
            keys::NEXT => (active + 1).min(last),
            keys::PREVIOUS => active.saturating_sub(1),
            keys::FIRST => 0,
            keys::LAST => last,
            key if keys::CHOOSE.contains(&key) => return self.choose(active, cx),
            key if keys::CLOSE.contains(&key) => return self.close(cx),
            _ => return,
        };
        self.active = Some(next);
        cx.stop_propagation();
        cx.notify();
    }

    fn option(
        &self,
        index: usize,
        entry: Entry,
        is_current: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let colors = colors(cx);
        let is_ported = entry.choice != Choice::Add;
        let leading = match entry.status {
            Some(status) => status_dot(status, cx).into_any_element(),
            None => icon(icons::PLUS, ICON_SIZE, colors.foreground).into_any_element(),
        };
        let hint = if is_ported {
            entry.hint
        } else {
            Some(NOT_PORTED.to_owned())
        };
        let words = div()
            .flex_1()
            .min_w(px(0.0))
            .child(
                truncated(entry.label.clone())
                    .when(is_current, |label| label.font_weight(FontWeight::SEMIBOLD)),
            )
            .children(hint.map(|hint| {
                truncated(hint)
                    .type_xs()
                    .text_color(colors.muted_foreground)
            }));
        div()
            .id(("account-option", index))
            .role(Role::ListBoxOption)
            .aria_label(entry.label)
            .aria_selected(is_current)
            .flex()
            .items_center()
            .gap(px(8.0))
            .min_h(px(32.0))
            .rounded_sm()
            .px(px(8.0))
            .py(px(4.0))
            .when(self.active == Some(index), |option| option.bg(colors.muted))
            .child(leading)
            .child(words)
            .when(is_current, |option| {
                option.child(icon(icons::CHECK, CHECK_SIZE, colors.accent_ink))
            })
            .on_hover(cx.listener(move |this, inside: &bool, _, cx| {
                if *inside && this.active.is_some() {
                    this.active = Some(index);
                    cx.notify();
                }
            }))
            .when(is_ported, |option| {
                option
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.choose(index, cx)))
            })
    }

    /// The list opens away from the edge of the window its button is at.
    fn list(&self, opens_up: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let colors = colors(cx);
        let entries = self.entries(cx);
        let current = self.current(&entries, cx);
        let options: Vec<_> = entries
            .into_iter()
            .enumerate()
            .map(|(index, entry)| self.option(index, entry, current == Some(index), cx))
            .collect();
        let list = div()
            .id("account-list")
            .role(Role::ListBox)
            .aria_label(SWITCHER_LABEL)
            .track_focus(&self.list_focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close(cx)))
            .occlude()
            .w(LIST_WIDTH)
            .max_h(MAX_LIST_HEIGHT)
            .overflow_y_scroll()
            .rounded_md()
            .border_1()
            .border_color(colors.border_strong)
            .bg(colors.card)
            .text_color(colors.foreground)
            .p(px(4.0))
            .children(options);
        let anchor = if opens_up {
            Anchor::BottomLeft
        } else {
            Anchor::TopLeft
        };
        let place = div().absolute().left_0();
        let place = if opens_up {
            place.top(-GAP)
        } else {
            place.bottom(-GAP)
        };
        let list = anchored()
            .anchor(anchor)
            .snap_to_window_with_margin(WINDOW_MARGIN)
            .child(list);
        place.child(deferred(list).with_priority(1))
    }

    fn button(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let colors = colors(cx);
        let viewport = Viewport::of(window);
        let several = self.app.read(cx).accounts().len() > 1;
        let side = if several && viewport.is_small_up() {
            SIDEBAR_SIDE
        } else {
            HEADER_SIDE
        };
        let (label, drawing) = if several {
            (SWITCHER_LABEL, icons::ACCOUNTS)
        } else {
            (ADD, icons::PLUS)
        };
        const GROUP: &str = "account-button";
        let is_open = self.active.is_some();
        let button = pressable(GROUP, label, cx)
            .group(GROUP)
            .aria_expanded(is_open)
            .flex()
            .items_center()
            .justify_center()
            .size(side)
            .rounded_md()
            .when(is_open, |button| button.bg(colors.muted))
            .hover(|style| style.bg(colors.muted))
            .child(
                icon(drawing, ICON_SIZE, colors.muted_foreground)
                    .group_hover(GROUP, |style| style.text_color(colors.foreground)),
            )
            .when(several, |button| {
                button.on_click(cx.listener(|this, _, window, cx| this.toggle(window, cx)))
            });
        let list = is_open.then(|| self.list(viewport.is_medium_up(), cx));
        div().relative().flex_none().child(button).children(list)
    }
}

impl Render for AccountSwitcher {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = self.entries(cx);
        let current = self.current(&entries, cx);
        let Some(entry) = current.and_then(|index| entries.into_iter().nth(index)) else {
            return div();
        };
        let muted = colors(cx).muted_foreground;
        let name = div()
            .flex()
            .min_w(px(0.0))
            .items_center()
            .gap(px(8.0))
            .font_weight(FontWeight::SEMIBOLD)
            .children(entry.status.map(|status| status_dot(status, cx)))
            .child(truncated(entry.label));
        let hint = entry.hint.map(|hint| {
            truncated(hint)
                .mt(px(2.0))
                .pl(px(16.0))
                .type_xs()
                .text_color(muted)
        });
        div()
            .min_w(px(0.0))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(name)
                    .child(self.button(window, cx)),
            )
            .children(hint)
    }
}
