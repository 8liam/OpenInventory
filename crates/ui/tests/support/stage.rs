use super::{Fixture, Probe, TestHost};
use gpui::{Context, Entity, IntoElement, Render, TestAppContext, Window, prelude::*, px, size};
use oi_core::theme::{PaletteId, ResolvedScheme};
use oi_ui::app::prepare;
use oi_ui::components::dialog::DialogLayer;
use oi_ui::components::window_root::window_root;
use oi_ui::platform::Host;
use oi_ui::theme::Theme;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

/// One view in a window with the app's own root, for parts no page uses yet.
pub struct Stage<V: Render> {
    pub view: Entity<V>,
    pub host: Rc<TestHost>,
    probe: Probe,
    _fixture: Fixture,
}

struct Root<V: Render> {
    view: Entity<V>,
    dialogs: Entity<DialogLayer>,
}

impl<V: Render> Render for Root<V> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window_root(self.view.clone(), &self.dialogs, cx)
    }
}

impl<V: Render> Stage<V> {
    pub fn new(
        (width, height): (f32, f32),
        scheme: ResolvedScheme,
        cx: &mut TestAppContext,
        build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    ) -> Self {
        let fixture = Fixture::start("main");
        let host = Rc::new(TestHost::new(fixture.native_host()));
        let shared: Rc<dyn Host> = host.clone();
        cx.update(|cx| {
            cx.set_reduce_motion(true);
            prepare(shared, Vec::new(), cx);
            Theme::new(PaletteId::Default, scheme).apply(cx);
        });
        let window = cx.open_window(size(px(width), px(height)), |window, cx| Root {
            view: cx.new(|cx| build(window, cx)),
            dialogs: cx.new(|cx| DialogLayer::new(window, cx)),
        });
        let view = window.update(cx, |root, _, _| root.view.clone()).unwrap();
        let mut stage = Self {
            view,
            host,
            probe: Probe::new(window.into(), cx),
            _fixture: fixture,
        };
        stage.settle();
        stage
    }

    pub fn update<R>(&mut self, act: impl FnOnce(&mut V, &mut Window, &mut Context<V>) -> R) -> R {
        let view = self.view.clone();
        let outcome = self
            .cx
            .update(|window, cx| view.update(cx, |view, cx| act(view, window, cx)));
        self.settle();
        outcome
    }
}

impl<V: Render> Deref for Stage<V> {
    type Target = Probe;

    fn deref(&self) -> &Probe {
        &self.probe
    }
}

impl<V: Render> DerefMut for Stage<V> {
    fn deref_mut(&mut self) -> &mut Probe {
        &mut self.probe
    }
}
