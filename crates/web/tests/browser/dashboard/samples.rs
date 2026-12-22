//! The data of `tools/goldens/dashboard.cases.tsx`.

use oi_core::items::dashboard_types::Dashboard;
use std::collections::HashMap;
use std::sync::Arc;

const DATA: &str = include_str!("../../../tools/goldens/data/dashboard.json");

/// `full`, `partial` or `empty`.
pub fn dashboard(name: &str) -> Dashboard {
    let mut all: HashMap<String, Dashboard> = serde_json::from_str(DATA).unwrap();
    all.remove(name).unwrap()
}

/// `dashboard`, as the components share it.
pub fn shared(name: &str) -> Arc<Dashboard> {
    Arc::new(dashboard(name))
}
