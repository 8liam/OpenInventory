use super::not_ported::not_ported;
use crate::state::{AppState, Route};
use gpui::{Context, Entity, IntoElement, Render, Window};

pub struct StoragePage;

impl StoragePage {
    pub fn new(_: Entity<AppState>, _: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for StoragePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        not_ported(Route::Storage, cx)
    }
}
