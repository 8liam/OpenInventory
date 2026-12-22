use leptos::mount::{UnmountHandle, mount_to};
use leptos::prelude::*;
use leptos::tachys::view::Mountable;
use oi_web::router::provide_router;
use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::HtmlElement;

/// A component on the page, in an element of its own. Dropping it unmounts it.
pub struct Mounted<M: Mountable> {
    host: HtmlElement,
    handle: Rc<RefCell<Option<UnmountHandle<M>>>>,
}

thread_local! {
    static UNMOUNTS: RefCell<Vec<Box<dyn FnOnce()>>> = const { RefCell::new(Vec::new()) };
}

/// Takes away what failed tests left behind. A panic drops nothing here, so without this their
/// pages would go on answering snapshots and holding the focus, and fail the tests after them.
pub fn unmount_leftovers() {
    for unmount in UNMOUNTS.take() {
        unmount();
    }
}

impl<M: Mountable> Mounted<M> {
    pub fn unmount(&mut self) {
        drop(self.handle.borrow_mut().take());
    }
}

impl<M: Mountable> Deref for Mounted<M> {
    type Target = HtmlElement;
    fn deref(&self) -> &HtmlElement {
        &self.host
    }
}

impl<M: Mountable> Drop for Mounted<M> {
    fn drop(&mut self) {
        self.unmount();
        self.host.remove();
    }
}

/// The spacer `OutOfSight` puts at the top of the page.
pub const SPACER_ID: &str = "spacer";

/// The page has no stylesheet here. A list that opens over the page must not take part in its
/// layout even so: scrolling an option into view would scroll the page, and that closes the list.
const OVERLAY_CSS: &str = ".fixed { position: fixed; }";
const OVERLAY_ID: &str = "overlay-css";

fn style_overlays() {
    if document().get_element_by_id(OVERLAY_ID).is_some() {
        return;
    }
    let style = document().create_element("style").unwrap();
    style.set_id(OVERLAY_ID);
    style.set_text_content(Some(OVERLAY_CSS));
    document().head().unwrap().append_child(&style).unwrap();
}

/// Mounts what `render` returns and waits until its effects have run.
pub async fn mount<V: IntoView + 'static>(
    render: impl FnOnce() -> V + 'static,
) -> Mounted<<View<V> as leptos::tachys::view::Render>::State> {
    style_overlays();
    let host: HtmlElement = document().create_element("div").unwrap().unchecked_into();
    // At the top, so that what a test uses is in view however much the runner has printed below.
    // A test that wants to be out of view has put a spacer there first.
    match document().get_element_by_id(SPACER_ID) {
        Some(spacer) => spacer.after_with_node_1(&host).unwrap(),
        None => document()
            .body()
            .unwrap()
            .prepend_with_node_1(&host)
            .unwrap(),
    }
    window().scroll_to_with_x_and_y(0.0, 0.0);
    let handle = mount_to(host.clone(), move || render().into_view());
    let handle = Rc::new(RefCell::new(Some(handle)));
    // A test that ended well has dropped its handle.
    let (left, place) = (Rc::downgrade(&handle), host.clone());
    let unmount = move || {
        if let Some(left) = left.upgrade() {
            drop(left.borrow_mut().take());
            place.remove();
        }
    };
    UNMOUNTS.with_borrow_mut(|unmounts| unmounts.push(Box::new(unmount)));
    settle().await;
    Mounted { host, handle }
}

/// Opens `url` without loading anything, as if the browser were there already.
pub fn go_to(url: &str) {
    let history = window().history().unwrap();
    history
        .replace_state_with_url(&JsValue::NULL, "", Some(url))
        .unwrap();
}

/// `mount` inside a router that is at `url`, so links and search parameters work.
pub async fn mount_at<V: IntoView + 'static>(
    url: &str,
    render: impl FnOnce() -> V + 'static,
) -> Mounted<<View<V> as leptos::tachys::view::Render>::State> {
    go_to(url);
    mount(move || {
        provide_router();
        render()
    })
    .await
}

/// Waits until signals, effects and what they schedule have reached the DOM, and until the browser
/// has sent the events it holds back until it draws, such as `scroll` and a dialog's `close`.
pub async fn settle() {
    sleep(Duration::ZERO).await;
    frame().await;
    sleep(Duration::ZERO).await;
}

async fn frame() {
    let promise = web_sys::js_sys::Promise::new(&mut |resolve, _| {
        window().request_animation_frame(&resolve).unwrap();
    });
    wasm_bindgen_futures::JsFuture::from(promise).await.unwrap();
}

/// Waits for something the browser does in its own time, such as going back in history.
pub async fn until(done: impl Fn() -> bool) {
    for _ in 0..100 {
        if done() {
            return settle().await;
        }
        sleep(Duration::from_millis(20)).await;
    }
    panic!("waited two seconds in vain");
}

pub async fn sleep(duration: Duration) {
    let promise = web_sys::js_sys::Promise::new(&mut |resolve, _| {
        window()
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                &resolve,
                i32::try_from(duration.as_millis()).unwrap(),
            )
            .unwrap();
    });
    wasm_bindgen_futures::JsFuture::from(promise).await.unwrap();
}
