use gpui::{
    AnyWindowHandle, Bounds, KeyUpEvent, Keystroke, Modifiers, Pixels, Point, Size, TestAppContext,
    VisualTestContext, px, size,
};
use std::time::Duration;

/// Eyes and hands in a window: finds text, clicks and presses keys.
pub struct Probe {
    pub cx: VisualTestContext,
}

impl Probe {
    pub fn new(window: AnyWindowHandle, cx: &TestAppContext) -> Self {
        let mut cx = VisualTestContext::from_window(window, cx);
        // GPUI tells nobody about the focus in a window that is not the active one.
        cx.update(|window, _| window.activate_window());
        Self { cx }
    }

    /// Lets everything that can run finish, and draws the outcome.
    pub fn settle(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    pub fn resize(&mut self, (width, height): (f32, f32)) {
        let new_size: Size<Pixels> = size(px(width), px(height));
        self.cx.simulate_resize(new_size);
        self.settle();
    }

    /// Where `text` is drawn. Of several, the one drawn last.
    pub fn find(&mut self, text: &str) -> Option<Bounds<Pixels>> {
        // GPUI wants a name that lives for ever, and a test's few are cheap.
        let selector = Box::leak(format!("text:{text}").into_boxed_str());
        self.cx.debug_bounds(selector)
    }

    pub fn at(&mut self, text: &str) -> Bounds<Pixels> {
        self.find(text)
            .unwrap_or_else(|| panic!("{text:?} is not on screen"))
    }

    #[track_caller]
    pub fn shows(&mut self, texts: &[&str]) {
        let missing: Vec<_> = texts
            .iter()
            .filter(|text| self.find(text).is_none())
            .collect();
        assert!(missing.is_empty(), "not on screen: {missing:?}");
    }

    #[track_caller]
    pub fn hides(&mut self, texts: &[&str]) {
        let present: Vec<_> = texts
            .iter()
            .filter(|text| self.find(text).is_some())
            .collect();
        assert!(present.is_empty(), "still on screen: {present:?}");
    }

    pub fn click(&mut self, text: &str) {
        let place = self.at(text).center();
        self.click_at(place);
    }

    pub fn click_at(&mut self, place: Point<Pixels>) {
        self.cx.simulate_click(place, Modifiers::none());
        self.settle();
    }

    pub fn hover(&mut self, place: Point<Pixels>) {
        self.cx.simulate_mouse_move(place, None, Modifiers::none());
        self.settle();
    }

    pub fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.settle();
    }

    /// Presses a key and lets it go, which is what presses a button.
    pub fn strike(&mut self, key: &str) {
        self.press(key);
        self.cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke {
                key: key.to_owned(),
                ..Keystroke::default()
            },
        });
        self.settle();
    }

    pub fn type_text(&mut self, text: &str) {
        self.cx.simulate_input(text);
        self.settle();
    }

    pub fn wait(&mut self, time: Duration) {
        self.cx.executor().advance_clock(time);
        self.settle();
    }
}
