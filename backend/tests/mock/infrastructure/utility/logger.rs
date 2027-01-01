use std::sync::{Arc, Mutex};

use backend::domain::{
    contracts::utility::Logger,
    models::{
        AppContext,
        logger::{Level, Meta},
    },
};

#[derive(Clone, Debug, PartialEq)]
pub struct LogEntry {
    pub level: Level,
    pub tag: String,
    pub message: String,
    pub meta: Option<Meta>,
}

#[derive(Clone, Default)]
pub struct MockLogger {
    entries: Arc<Mutex<Vec<LogEntry>>>,
}

impl MockLogger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entries(&self) -> Vec<LogEntry> {
        self.entries.lock().unwrap().clone()
    }

    pub fn has(&self, level: Level, tag: &str) -> bool {
        self.entries
            .lock()
            .unwrap()
            .iter()
            .any(|entry| entry.level == level && entry.tag == tag)
    }

    pub fn has_error_code(&self, level: Level, tag: &str, code: &str) -> bool {
        self.entries.lock().unwrap().iter().any(|entry| {
            entry.level == level
                && entry.tag == tag
                && entry
                    .meta
                    .as_ref()
                    .and_then(|meta| meta.get("error_code"))
                    .is_some_and(|value| value == &code.into())
        })
    }
}

impl Logger for MockLogger {
    fn log(
        &self,
        _context: &AppContext,
        level: Level,
        tag: &str,
        message: &str,
        meta: Option<&Meta>,
    ) {
        self.entries.lock().unwrap().push(LogEntry {
            level,
            tag: tag.to_owned(),
            message: message.to_owned(),
            meta: meta.cloned(),
        });
    }
}
