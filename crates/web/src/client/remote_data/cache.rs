use oi_core::storage::config::remote_data::{CACHE_MAX_ENTRIES, UNCACHED_PATH_PREFIXES};
use std::any::Any;
use std::cell::RefCell;
use std::sync::Arc;

/// A response and when it arrived (epoch ms).
pub struct Response<T> {
    pub data: Arc<T>,
    pub at: i64,
}

impl<T> Clone for Response<T> {
    fn clone(&self) -> Self {
        Self {
            data: Arc::clone(&self.data),
            at: self.at,
        }
    }
}

struct Entry {
    path: String,
    data: Arc<dyn Any + Send + Sync>,
    at: i64,
}

/// Last good response per path and when it arrived, so revisiting a page shows data instantly
/// while it refetches. Oldest first.
#[derive(Default)]
struct Cache(Vec<Entry>);

impl Cache {
    fn read<T: Send + Sync + 'static>(&self, path: &str) -> Option<Response<T>> {
        let entry = self.0.iter().find(|entry| entry.path == path)?;
        let data = Arc::clone(&entry.data).downcast().ok()?;
        Some(Response { data, at: entry.at })
    }

    fn write<T: Send + Sync + 'static>(&mut self, path: &str, response: Response<T>) {
        if is_uncached(path) {
            return;
        }
        self.0.retain(|entry| entry.path != path);
        if self.0.len() == CACHE_MAX_ENTRIES {
            self.0.remove(0);
        }
        self.0.push(Entry {
            path: path.to_owned(),
            data: response.data,
            at: response.at,
        });
    }
}

fn is_uncached(path: &str) -> bool {
    let mut prefixes = UNCACHED_PATH_PREFIXES.iter();
    prefixes.any(|prefix| path.starts_with(prefix))
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::default();
}

/// The cached response of `path`, unless it was read as another type.
pub fn read_cache<T: Send + Sync + 'static>(path: &str) -> Option<Response<T>> {
    CACHE.with_borrow(|cache| cache.read(path))
}

pub fn write_cache<T: Send + Sync + 'static>(path: &str, response: Response<T>) {
    CACHE.with_borrow_mut(|cache| cache.write(path, response));
}

pub fn clear_cache() {
    CACHE.with_borrow_mut(|cache| cache.0.clear());
}

#[cfg(test)]
mod tests {
    use super::{Cache, Response};
    use std::sync::Arc;

    fn response(text: &str, at: i64) -> Response<String> {
        Response {
            data: Arc::new(text.to_owned()),
            at,
        }
    }

    fn read(cache: &Cache, path: &str) -> Option<(String, i64)> {
        let found = cache.read::<String>(path)?;
        Some(((*found.data).clone(), found.at))
    }

    #[test]
    fn the_seventeenth_response_pushes_out_the_oldest_one_written() {
        let mut cache = Cache::default();
        for index in 0..16 {
            cache.write(&format!("/api/{index}"), response("old", index));
        }
        // Writing it again makes the first the newest, so the second is now the oldest.
        cache.write("/api/0", response("new", 100));
        cache.write("/api/16", response("last", 101));
        assert_eq!(read(&cache, "/api/0"), Some(("new".to_owned(), 100)));
        assert_eq!(read(&cache, "/api/1"), None);
        assert_eq!(read(&cache, "/api/2"), Some(("old".to_owned(), 2)));
        assert_eq!(read(&cache, "/api/16"), Some(("last".to_owned(), 101)));
    }

    #[test]
    fn paths_with_one_url_per_selection_are_not_kept() {
        let mut cache = Cache::default();
        for path in [
            "/api/tradeup/odds?ids=1",
            "/api/tradeup/find?rarity=x",
            "/api/tradeup?rarity=x",
        ] {
            cache.write(path, response("data", 1));
        }
        assert_eq!(read(&cache, "/api/tradeup/odds?ids=1"), None);
        assert_eq!(read(&cache, "/api/tradeup/find?rarity=x"), None);
        assert!(read(&cache, "/api/tradeup?rarity=x").is_some());
    }

    #[test]
    fn a_response_read_as_another_type_is_a_miss() {
        let mut cache = Cache::default();
        cache.write("/api/items", response("data", 1));
        assert!(cache.read::<u32>("/api/items").is_none());
    }
}
