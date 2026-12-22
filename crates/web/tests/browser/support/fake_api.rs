//! `test/fake-api.ts`: `fetch` and `EventSource` replaced by scripted ones.

use super::{settle, unmount_leftovers};
use leptos::prelude::window;
use oi_core::storage::types::AppSnapshot;
use oi_web::client::forget_everything;
use oi_web::stores::{
    Persisted, SELECTED_ACCOUNT, SelectedAccount, close_sign_in_dialog, open_add_account,
    reset_settings,
};
use serde_json::Value;
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;
use std::thread::LocalKey;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::future_to_promise;
use web_sys::js_sys::{Array, Function, Promise, Reflect, TypeError};
use web_sys::{AbortSignal, EventSource, MessageEvent, MessageEventInit, Response, ResponseInit};

const FETCH: &str = "fetch";
const EVENT_SOURCE: &str = "EventSource";
const READY_STATE: &str = "readyState";

/// The constructor of a stream that never connects. Each one is added to the array `opened`.
const FAKE_EVENT_SOURCE: &str = "
    return function (url) {
        this.url = url;
        this.readyState = 0;
        this.onmessage = null;
        this.onerror = null;
        this.close = () => { this.readyState = 2; };
        opened.push(this);
    };";

/// One request the app made.
#[derive(Clone, Debug)]
pub struct FetchCall {
    pub path: String,
    pub method: String,
    pub body: Option<Value>,
    signal: Option<AbortSignal>,
}

impl FetchCall {
    /// Whether the app cancelled it. The fake answers all the same, as a server may.
    pub fn aborted(&self) -> bool {
        self.signal.as_ref().is_some_and(AbortSignal::aborted)
    }
}

/// How the server answers.
#[derive(Clone)]
pub struct Reply {
    /// `None` drops the connection.
    answer: Option<(u16, String)>,
    gate: Option<Gate>,
}

impl Reply {
    pub fn json(body: Value) -> Self {
        Self::status(200, body)
    }

    pub fn status(status: u16, body: Value) -> Self {
        Self::text(status, &body.to_string())
    }

    /// An answer that need not be JSON, such as a proxy's error page.
    pub fn text(status: u16, body: &str) -> Self {
        Self {
            answer: Some((status, body.to_owned())),
            gate: None,
        }
    }

    /// The server cannot be reached.
    pub fn offline() -> Self {
        Self {
            answer: None,
            gate: None,
        }
    }

    /// Holds the answer back until the gate opens, and for ever if it never does.
    pub fn after(mut self, gate: &Gate) -> Self {
        self.gate = Some(gate.clone());
        self
    }

    async fn deliver(self) -> Result<JsValue, JsValue> {
        if let Some(gate) = self.gate {
            wasm_bindgen_futures::JsFuture::from(gate.opened).await?;
        }
        let Some((status, body)) = self.answer else {
            return Err(TypeError::new("Failed to fetch").into());
        };
        let options = ResponseInit::new();
        options.set_status(status);
        Response::new_with_opt_str_and_init(Some(&body), &options).map(Into::into)
    }
}

/// Lets a test decide when a reply arrives, and so in which order several do.
#[derive(Clone)]
pub struct Gate {
    opened: Promise,
    open: Function,
}

impl Gate {
    pub fn new() -> Self {
        let mut open = None;
        let opened = Promise::new(&mut |resolve, _| open = Some(resolve));
        Self {
            opened,
            open: open.unwrap(),
        }
    }

    /// Lets the reply through and waits until the app has dealt with it.
    pub async fn open(&self) {
        self.open.call0(&JsValue::NULL).unwrap();
        for _ in 0..3 {
            settle().await;
        }
    }
}

type Responder = (String, Box<dyn Fn(&FetchCall) -> Reply>);

/// The server, as long as this is alive. Installing it also forgets what earlier tests loaded,
/// picked and set. Mount after installing, and keep it until the end of the test.
pub struct FakeApi {
    calls: Rc<RefCell<Vec<FetchCall>>>,
    responders: Rc<RefCell<Vec<Responder>>>,
    sources: Array,
    real: [(&'static str, JsValue); 2],
    _fetch: Closure<dyn Fn(JsValue, JsValue) -> Promise>,
}

impl FakeApi {
    pub fn install() -> Self {
        unmount_leftovers();
        forget_everything();
        reset_settings();
        SELECTED_ACCOUNT.set(SelectedAccount::parse(None));
        // Opening it is what clears an earlier account and outcome.
        open_add_account();
        close_sign_in_dialog();
        let calls = Rc::<RefCell<Vec<FetchCall>>>::default();
        let responders = Rc::<RefCell<Vec<Responder>>>::default();
        let (record, scripts) = (Rc::clone(&calls), Rc::clone(&responders));
        let fetch = Closure::<dyn Fn(JsValue, JsValue) -> Promise>::new(move |path, options| {
            let call = read_call(&path, &options);
            record.borrow_mut().push(call.clone());
            let scripts = scripts.borrow();
            let script = scripts
                .iter()
                .rev()
                .find(|(prefix, _)| call.path.starts_with(prefix));
            let reply = script.map_or_else(
                || Reply::json(Value::Object(serde_json::Map::new())),
                |(_, respond)| respond(&call),
            );
            future_to_promise(reply.deliver())
        });
        let sources = Array::new();
        let event_source = Function::new_with_args("opened", FAKE_EVENT_SOURCE)
            .call1(&JsValue::NULL, &sources)
            .unwrap();
        let real = [
            (FETCH, real(FETCH, &REAL_FETCH)),
            (EVENT_SOURCE, real(EVENT_SOURCE, &REAL_EVENT_SOURCE)),
        ];
        replace(FETCH, fetch.as_ref());
        replace(EVENT_SOURCE, &event_source);
        Self {
            calls,
            responders,
            sources,
            real,
            _fetch: fetch,
        }
    }

    /// Answers requests whose path starts with `prefix`; the last one registered wins. Without
    /// one, a request gets `{}`.
    pub fn respond(&self, prefix: &str, responder: impl Fn(&FetchCall) -> Reply + 'static) {
        self.responders
            .borrow_mut()
            .push((prefix.to_owned(), Box::new(responder)));
    }

    /// Every request so far, oldest first.
    pub fn calls(&self) -> Vec<FetchCall> {
        self.calls.borrow().clone()
    }

    /// The requests whose path starts with `prefix`.
    pub fn calls_to(&self, prefix: &str) -> Vec<FetchCall> {
        let mut calls = self.calls();
        calls.retain(|call| call.path.starts_with(prefix));
        calls
    }

    /// Sends a snapshot down every open stream.
    pub async fn push(&self, snapshot: &AppSnapshot) {
        self.push_text(&serde_json::to_string(snapshot).unwrap())
            .await;
    }

    /// Sends anything down every open stream.
    pub async fn push_text(&self, data: &str) {
        let options = MessageEventInit::new();
        options.set_data(&data.into());
        for source in self.open_streams() {
            set(&source, READY_STATE, EventSource::OPEN);
            let event = MessageEvent::new_with_event_init_dict("message", &options).unwrap();
            source.onmessage().unwrap().call1(&source, &event).unwrap();
        }
        settle().await;
    }

    /// Breaks every open stream. The browser gives up on a stream that is `closed`, as after a
    /// proxy's 502, and otherwise reconnects by itself.
    pub async fn drop_streams(&self, closed: bool) {
        for source in self.open_streams() {
            let state = if closed {
                EventSource::CLOSED
            } else {
                EventSource::CONNECTING
            };
            set(&source, READY_STATE, state);
            source.onerror().unwrap().call0(&source).unwrap();
        }
        settle().await;
    }

    /// The streams the app has not closed.
    pub fn open_streams(&self) -> Vec<EventSource> {
        let sources = self.sources.iter().map(JsCast::unchecked_into);
        sources
            .filter(|source: &EventSource| source.ready_state() != EventSource::CLOSED)
            .collect()
    }

    /// How many streams the app has opened.
    pub fn streams_opened(&self) -> u32 {
        self.sources.length()
    }
}

impl Drop for FakeApi {
    fn drop(&mut self) {
        for (name, real) in &self.real {
            replace(name, real);
        }
    }
}

thread_local! {
    static REAL_FETCH: OnceCell<JsValue> = const { OnceCell::new() };
    static REAL_EVENT_SOURCE: OnceCell<JsValue> = const { OnceCell::new() };
}

/// The browser's own `name`, kept from the first time: a test that fails never puts it back.
fn real(name: &str, kept: &'static LocalKey<OnceCell<JsValue>>) -> JsValue {
    kept.with(|kept| {
        kept.get_or_init(|| Reflect::get(&window(), &name.into()).unwrap())
            .clone()
    })
}

fn replace(name: &str, value: &JsValue) {
    set(&window(), name, value);
}

fn set(target: &JsValue, name: &str, value: impl Into<JsValue>) {
    Reflect::set(target, &name.into(), &value.into()).unwrap();
}

fn read_call(path: &JsValue, options: &JsValue) -> FetchCall {
    let option = |name: &str| Reflect::get(options, &name.into()).unwrap_or(JsValue::UNDEFINED);
    FetchCall {
        path: path.as_string().unwrap(),
        method: option("method").as_string().unwrap_or("GET".to_owned()),
        body: option("body")
            .as_string()
            .map(|body| serde_json::from_str(&body).unwrap_or(Value::String(body))),
        signal: option("signal").dyn_into().ok(),
    }
}
