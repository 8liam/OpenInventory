use super::config::{ADD_ICON_SIZE, FRAME, PADDING, WIDE_ROW};
use super::row::{LabelChange, RowLayout, account_row};
use crate::assets::icons;
use crate::components::add_account_dialog::open_sign_in;
use crate::components::button::small_button;
use crate::components::dialog::{Confirmation, confirm_danger, fall_back_to};
use crate::components::icon::icon;
use crate::components::panel::card;
use crate::components::settings_section::{SectionExtras, settings_section};
use crate::components::text::text;
use crate::state::AppState;
use crate::theme::colors;
use gpui::{
    Context, Div, Entity, FocusHandle, IntoElement, Pixels, Render, Role, SharedString, Stateful,
    Subscription, Window, div, prelude::*, px,
};
use oi_core::accounts::types::AccountLabel;
use oi_core::copy::accounts as copy;
use std::collections::HashMap;

/// Settings > Accounts: every tracked account with its label and a way to remove it, and adding
/// another.
pub struct AccountsPanel {
    app: Entity<AppState>,
    /// How wide the panel is.
    width: Pixels,
    /// The labels that are being stored or could not be, by account.
    changes: HashMap<String, LabelChange>,
    add: FocusHandle,
    _watch: Subscription,
}

impl AccountsPanel {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        Self {
            _watch: cx.observe(&app, |_, _, cx| cx.notify()),
            app,
            width: px(0.0),
            changes: HashMap::new(),
            add: cx.focus_handle(),
        }
    }

    /// The page knows how much room it gives the panel.
    pub fn set_width(&mut self, width: Pixels) {
        self.width = width;
    }

    /// While a label is being stored, another choice is ignored.
    pub(super) fn set_label(
        &mut self,
        id: &str,
        label: Option<AccountLabel>,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.changes.get(id), Some(LabelChange::Saving)) {
            return;
        }
        let answer = self.app.read(cx).label_account(id, label, cx);
        let id = id.to_owned();
        self.changes.insert(id.clone(), LabelChange::Saving);
        cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // The panel may be gone by now.
            let _ = this.update(cx, |this, cx| {
                match answer {
                    Ok(()) => this.changes.remove(&id),
                    Err(error) => {
                        let failed = LabelChange::Failed(error.to_string().into());
                        this.changes.insert(id, failed)
                    }
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn ask_to_remove(
        &self,
        id: &str,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let words = Confirmation {
            title: copy::remove_title(name).into(),
            warning: copy::REMOVE_WARNING.into(),
            effects: copy::REMOVE_EFFECTS.map(Into::into).to_vec(),
            acknowledgement: copy::REMOVE_CHECKBOX.into(),
            confirm: copy::REMOVE_CONFIRM.into(),
            working: copy::REMOVE_WORKING.into(),
            cancel: copy::CANCEL.into(),
        };
        let (app, add, id) = (self.app.clone(), self.add.clone(), id.to_owned());
        confirm_danger(words, window, cx, move |_, cx| {
            let answer = app.read(cx).remove_account(&id, cx);
            let add = add.clone();
            cx.spawn(async move |cx| {
                let answer = answer.await;
                answer.map_err(|error| SharedString::from(error.to_string()))?;
                // The button that asked goes away with its row.
                cx.update(|cx| fall_back_to(add, cx));
                Ok(())
            })
        });
    }

    fn add_button(&self, cx: &Context<Self>) -> Stateful<Div> {
        let app = self.app.clone();
        let plus = icon(icons::PLUS, ADD_ICON_SIZE, colors(cx).foreground);
        small_button("add-account", copy::ADD, false, cx)
            .track_focus(&self.add.clone().tab_index(0).tab_stop(true))
            .child(plus)
            .child(text(copy::ADD))
            .on_click(move |_, window, cx| open_sign_in(&app, None, window, cx))
    }
}

impl Render for AccountsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let border = colors(cx).border;
        let row_width = self.width - (PADDING + FRAME) * 2.0;
        let layout = if row_width >= WIDE_ROW {
            RowLayout::SideBySide
        } else {
            RowLayout::Stacked
        };
        let accounts = self.app.read(cx).accounts();
        let last = accounts.len().saturating_sub(1);
        let rows: Vec<_> = accounts
            .iter()
            .enumerate()
            .map(|(index, account)| {
                let change = self.changes.get(&account.account.steam_id);
                account_row(account, change, layout, &self.app, cx)
                    .when(index > 0, |row| {
                        row.border_t_1().border_color(border).pt(px(12.0))
                    })
                    .when(index < last, |row| row.pb(px(12.0)))
            })
            .collect();
        let list = div()
            .id("accounts")
            .role(Role::List)
            .px(PADDING)
            .py(px(12.0))
            .children(rows);
        let extras = SectionExtras {
            description: Some(copy::SETTINGS_BODY),
            action: Some(self.add_button(cx).into_any_element()),
        };
        let content = card(cx).child(list);
        settings_section(copy::SETTINGS_TITLE, extras, content, cx)
    }
}
