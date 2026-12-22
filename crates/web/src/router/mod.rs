//! The app's router: eight fixed paths, the address bar as a signal, and search parameters read
//! and written the way TanStack Router did, so old links and bookmarks keep working.

mod config;
mod link;
mod location;
mod route;
mod search;

pub use config::{NOT_FOUND, QUERY_KEY, TAB_KEY, VIEW_KEY};
pub use link::Link;
pub use location::{HistoryMode, Router, provide_router, use_router};
pub use route::Route;
pub use search::Search;
