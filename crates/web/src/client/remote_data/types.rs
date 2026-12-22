use leptos::prelude::*;
use std::sync::Arc;

/// What a page has of the data it asked for.
#[derive(Debug)]
pub enum RemoteData<T> {
    Loading,
    Error {
        /// Why, as the server or the browser put it.
        message: String,
        /// The user pressed Retry and the answer is not in yet.
        retrying: bool,
    },
    Ready(Arc<T>),
}

/// `RemoteData` without its contents, for a view that only has to pick what to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteStatus {
    Loading,
    Error,
    Ready,
}

impl<T> RemoteData<T> {
    pub const fn status(&self) -> RemoteStatus {
        match self {
            Self::Loading => RemoteStatus::Loading,
            Self::Error { .. } => RemoteStatus::Error,
            Self::Ready(_) => RemoteStatus::Ready,
        }
    }

    pub fn ready(&self) -> Option<&Arc<T>> {
        match self {
            Self::Ready(data) => Some(data),
            Self::Loading | Self::Error { .. } => None,
        }
    }
}

impl<T> Clone for RemoteData<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Loading => Self::Loading,
            Self::Error { message, retrying } => Self::Error {
                message: message.clone(),
                retrying: *retrying,
            },
            Self::Ready(data) => Self::Ready(Arc::clone(data)),
        }
    }
}

/// Two responses are equal when they are the same one. Contents are never compared: they can
/// hold thousands of items, and a page may wait for a new response that says the same.
impl<T> PartialEq for RemoteData<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Loading, Self::Loading) => true,
            (
                Self::Error { message, retrying },
                Self::Error {
                    message: other_message,
                    retrying: other_retrying,
                },
            ) => message == other_message && retrying == other_retrying,
            (Self::Ready(data), Self::Ready(other)) => Arc::ptr_eq(data, other),
            _ => false,
        }
    }
}

/// What `use_remote_data` returns: the data as signals, and the way to ask again.
pub struct Remote<T: Send + Sync + 'static> {
    data: Memo<RemoteData<T>>,
    status: Memo<RemoteStatus>,
    retry: Callback<()>,
}

impl<T: Send + Sync + 'static> Clone for Remote<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for Remote<T> {}

impl<T: Send + Sync + 'static> Remote<T> {
    pub(super) fn new(data: Memo<RemoteData<T>>, retry: Callback<()>) -> Self {
        Self {
            data,
            status: Memo::new(move |_| data.read().status()),
            retry,
        }
    }

    pub fn data(self) -> Signal<RemoteData<T>> {
        self.data.into()
    }

    /// Changes only when the kind of view does. Choose between skeleton, error and content with
    /// this one, so a retry keeps the error's button and a refetch keeps the content.
    pub fn status(self) -> Signal<RemoteStatus> {
        self.status.into()
    }

    /// The response, once there is one.
    pub fn ready(self) -> Signal<Option<Arc<T>>> {
        let data = self.data;
        Signal::derive(move || data.read().ready().cloned())
    }

    /// For `LoadError`: why the load failed, or nothing.
    pub fn message(self) -> Signal<String> {
        let data = self.data;
        Signal::derive(move || match &*data.read() {
            RemoteData::Error { message, .. } => message.clone(),
            RemoteData::Loading | RemoteData::Ready(_) => String::new(),
        })
    }

    /// For `LoadError`: whether the user's retry is still running.
    pub fn retrying(self) -> Signal<bool> {
        let data = self.data;
        Signal::derive(move || matches!(&*data.read(), RemoteData::Error { retrying: true, .. }))
    }

    /// Fetches again at once.
    pub fn retry(self) -> Callback<()> {
        self.retry
    }
}
