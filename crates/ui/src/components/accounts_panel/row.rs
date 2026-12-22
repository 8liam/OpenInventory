use super::config::{LABEL_WIDTH, PROBLEM_INDENT};
use super::view::AccountsPanel;
use crate::components::account_actions::{account_actions, account_problem};
use crate::components::button::small_destructive_outline_button;
use crate::components::select::{Select, SelectOption};
use crate::components::status_dot::status_dot;
use crate::components::text::{paragraph, text, truncated};
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use gpui::{Context, Div, Entity, Role, SharedString, Stateful, div, prelude::*, px};
use oi_core::accounts::account_names::{account_name, auth_status_text, label_text};
use oi_core::accounts::types::AccountLabel;
use oi_core::copy::accounts as copy;
use oi_core::storage::types::AccountState;

/// What became of a new label, until the snapshot has it.
pub enum LabelChange {
    Saving,
    Failed(SharedString),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowLayout {
    /// The name on the left, the controls on the right. A long name is cut off.
    SideBySide,
    /// The controls below the name.
    Stacked,
}

fn labels() -> Vec<SelectOption<Option<AccountLabel>>> {
    let none = SelectOption::new(None, copy::UNLABELLED);
    let each = AccountLabel::ALL
        .iter()
        .map(|label| SelectOption::new(Some(*label), label_text(*label)));
    std::iter::once(none).chain(each).collect()
}

fn controls(
    account: &AccountState,
    change: Option<&LabelChange>,
    cx: &Context<AccountsPanel>,
) -> Div {
    let name = SharedString::from(account_name(account).to_owned());
    let id = SharedString::from(account.account.steam_id.clone());
    let choose = {
        let id = id.clone();
        cx.listener(move |this, label: &Option<AccountLabel>, _, cx| {
            this.set_label(&id, *label, cx);
        })
    };
    let label = Select::new(
        "label",
        copy::label_aria(&name),
        labels(),
        account.account.label,
        choose,
    );
    let remove = small_destructive_outline_button("remove", copy::remove_aria(&name), cx)
        .child(text(copy::REMOVE))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.ask_to_remove(&id, &name, window, cx);
        }));
    let saving = matches!(change, Some(LabelChange::Saving)).then(|| {
        text(copy::LABEL_SAVING)
            .id("saving")
            .role(Role::Status)
            .aria_label(copy::LABEL_SAVING)
            .type_xs()
            .text_color(colors(cx).muted_foreground)
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .children(saving)
        .child(div().w(LABEL_WIDTH).child(label))
        .child(remove)
}

/// One account: how it is connected, how to fix it, its label, and removing it.
pub fn account_row(
    account: &AccountState,
    change: Option<&LabelChange>,
    layout: RowLayout,
    app: &Entity<AppState>,
    cx: &Context<AccountsPanel>,
) -> Stateful<Div> {
    let colors = colors(cx);
    let id = &account.account.steam_id;
    let auth = &account.snapshot.auth;
    let identity = div()
        .flex()
        .min_w(px(0.0))
        .items_center()
        .gap(px(8.0))
        .child(status_dot(auth.status(), cx))
        .child(truncated(account_name(account).to_owned()))
        .child(
            text(auth_status_text(auth.status()))
                .flex_none()
                .type_xs()
                .text_color(colors.muted_foreground),
        );
    let head = div()
        .flex()
        .child(identity)
        .child(controls(account, change, cx));
    let head = match layout {
        RowLayout::SideBySide => head.items_center().justify_between().gap(px(12.0)),
        RowLayout::Stacked => head.flex_col().gap(px(8.0)),
    };
    let problem = auth.error_message().map(|message| {
        let message = paragraph(message.to_owned(), None).type_xs();
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .pl(PROBLEM_INDENT)
            .child(message.text_color(colors.destructive))
            .child(account_actions(id, app, cx))
    });
    let failure = match change {
        Some(LabelChange::Failed(message)) => {
            Some(account_problem("label-failed", message.clone(), cx))
        }
        Some(LabelChange::Saving) | None => None,
    };
    div()
        .id(id.clone())
        .role(Role::ListItem)
        .aria_label(account_name(account).to_owned())
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(head)
        .children(problem)
        .children(failure)
}
