use super::not_ported::not_ported;
use crate::state::{AppState, Route};
use gpui::{Context, Entity, IntoElement, Render, Window};

pub struct ItemsPage;

impl ItemsPage {
    pub fn new(_: Entity<AppState>, _: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for ItemsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        not_ported(Route::Items, cx)
    }
}
