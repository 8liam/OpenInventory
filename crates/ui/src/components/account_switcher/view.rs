use super::config::{ADD_SIDE, ICON_SIZE, LIST_WIDTH};
use super::options::{Choice, Entry, entries};
use crate::assets::icons;
use crate::components::add_account_dialog::open_sign_in;
use crate::components::button::pressable;
use crate::components::icon::icon;
use crate::components::select::{Select, SelectOption};
use crate::components::status_dot::status_dot;
use crate::components::text::truncated;
use crate::state::{AppState, Scope};
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Context, Div, Entity, FontWeight, IntoElement, Render, Stateful, Subscription, Window,
    div, prelude::*, px,
};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::copy::accounts::{ADD, SWITCHER_LABEL};

/// The account in view, and the list that changes it.
pub struct AccountSwitcher {
    app: Entity<AppState>,
    _watch: Subscription,
}

impl AccountSwitcher {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        Self {
            _watch: cx.observe(&app, |_, _, cx| cx.notify()),
            app,
        }
    }

    /// The entry in view now.
    fn current(&self, entries: &[Entry], cx: &App) -> Option<Entry> {
        let shown = Choice::Show(match self.app.read(cx).scope()? {
            Scope::All => ALL_ACCOUNTS.to_owned(),
            Scope::One(id) => id,
        });
        entries.iter().find(|entry| entry.choice == shown).cloned()
    }

    fn select(&self, entries: Vec<Entry>, current: &Entry) -> Select<Choice> {
        let options: Vec<SelectOption<Choice>> = entries.into_iter().map(Into::into).collect();
        let app = self.app.clone();
        let choose = move |choice: &Choice, window: &mut Window, cx: &mut App| match choice {
            Choice::Show(id) => app.update(cx, |app, cx| app.select_account(id, cx)),
            Choice::Add => open_sign_in(&app, None, window, cx),
        };
        let status = [Some(&current.label), current.hint.as_ref()];
        let status: Vec<&str> = status.into_iter().flatten().map(String::as_str).collect();
        Select::new(
            "accounts",
            SWITCHER_LABEL,
            options,
            current.choice.clone(),
            choose,
        )
        .icon(icons::ACCOUNTS)
        .list_min_width(LIST_WIDTH)
        .description(status.join(", "))
    }
}

/// With one account there is nothing to choose, so the button adds another.
fn add_button(app: &Entity<AppState>, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    const GROUP: &str = "add-account";
    let app = app.clone();
    pressable(GROUP, ADD, cx)
        .group(GROUP)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(ADD_SIDE)
        .rounded_md()
        .hover(|style| style.bg(colors.muted))
        .child(
            icon(icons::PLUS, ICON_SIZE, colors.muted_foreground)
                .group_hover(GROUP, |style| style.text_color(colors.foreground)),
        )
        .on_click(move |_, window, cx| open_sign_in(&app, None, window, cx))
}

impl Render for AccountSwitcher {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = entries(self.app.read(cx).accounts());
        let Some(current) = self.current(&entries, cx) else {
            return div();
        };
        let button = if entries.len() > 1 {
            self.select(entries, &current).into_any_element()
        } else {
            add_button(&self.app, cx).into_any_element()
        };
        let muted = colors(cx).muted_foreground;
        let name = div()
            .flex()
            .min_w(px(0.0))
            .items_center()
            .gap(px(8.0))
            .font_weight(FontWeight::SEMIBOLD)
            .children(current.status.map(|status| status_dot(status, cx)))
            .child(truncated(current.label));
        let hint = current.hint.map(|hint| {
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
                    .child(button),
            )
            .children(hint)
    }
}
