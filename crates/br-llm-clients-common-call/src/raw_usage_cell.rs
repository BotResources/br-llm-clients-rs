use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Map, Value};

#[derive(Clone, Default)]
pub struct RawUsageCell {
    held: Arc<Mutex<Option<Map<String, Value>>>>,
}

impl RawUsageCell {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self) -> Option<Map<String, Value>> {
        self.lock().clone()
    }

    pub(crate) fn set(&self, raw: Map<String, Value>) {
        *self.lock() = Some(raw);
    }

    fn lock(&self) -> MutexGuard<'_, Option<Map<String, Value>>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl fmt::Debug for RawUsageCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RawUsageCell")
            .field("holds", &self.lock().is_some())
            .finish()
    }
}
