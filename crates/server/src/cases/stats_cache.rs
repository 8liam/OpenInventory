use std::collections::HashMap;
use std::collections::hash_map::Entry as Slot;
use std::sync::{Arc, Mutex};

use jiff::tz::TimeZone;
use oi_core::cases::types::{CaseStats, OpeningKind};

use super::stats::build_case_stats;
use super::types::HistoryEvent;
use crate::db::{Database, DbError};
use crate::sync::lock;

/// One account's history at a version of the store, and the stats made from it so far.
struct Entry {
    version: u64,
    events: Vec<HistoryEvent>,
    stats: HashMap<OpeningKind, Arc<CaseStats>>,
}

/// Remembers each account's stats per kind until new history rows are stored.
pub struct CaseStatsCache {
    db: Arc<Database>,
    zone: TimeZone,
    entries: Mutex<HashMap<String, Entry>>,
}

impl CaseStatsCache {
    /// `zone` decides which month an opening falls in; it is the machine's own.
    pub fn new(db: Arc<Database>, zone: TimeZone) -> Self {
        Self {
            db,
            zone,
            entries: Mutex::default(),
        }
    }

    pub fn get(&self, steam_id: &str, kind: OpeningKind) -> Result<Arc<CaseStats>, DbError> {
        let mut entries = lock(&self.entries);
        // Read before the events: rows stored in between only cause one more reload.
        let version = self.db.history_version();
        entries.retain(|_, entry| entry.version == version);
        let Entry { events, stats, .. } = match entries.entry(steam_id.to_owned()) {
            Slot::Occupied(held) => held.into_mut(),
            Slot::Vacant(free) => free.insert(Entry {
                version,
                events: self.db.load_history_events(steam_id)?,
                stats: HashMap::new(),
            }),
        };
        let stats = stats
            .entry(kind)
            .or_insert_with(|| Arc::new(build_case_stats(events, kind, &self.zone)));
        Ok(Arc::clone(stats))
    }
}
