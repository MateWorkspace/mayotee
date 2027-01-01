use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

use crate::mock::support::fixtures::open_context;
use backend::domain::{
    contracts::utility::Logger,
    models::{
        AppContext,
        logger::{Format, Level, Meta, MetaValue},
    },
};
use backend::infrastructure::utility::WriterLogger;

#[derive(Clone)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn json_logger_writes_one_normalized_record_with_metadata() {
    let buffer = Buffer(Arc::new(Mutex::new(Vec::new())));
    let logger = WriterLogger::new(buffer.clone(), Format::Json, Level::Info);
    let context = AppContext {
        actor: None,
        request_id: None,
        trace_id: uuid::Uuid::from_u128(7),
        access: None,
        permissions: Vec::new(),
    };
    let mut meta = Meta::new();
    meta.insert("count".into(), MetaValue::Integer(2));
    meta.insert("not_a_number".into(), MetaValue::Float(f64::NAN));
    logger.info(&context, "unit/tag", "hello\nworld", Some(&meta));
    let text = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    assert_eq!(text.lines().count(), 1);
    let record: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(record["level"], "INFO");
    assert_eq!(record["actor"], "Unknown");
    assert_eq!(record["meta"]["count"], 2);
    assert!(record["meta"]["not_a_number"].is_null());
}

#[test]
fn level_filtering_prevents_output_and_plain_lines_quote_text() {
    let buffer = Buffer(Arc::new(Mutex::new(Vec::new())));
    let logger = WriterLogger::new(buffer.clone(), Format::Plain, Level::Error);
    logger.info(&open_context(), "tag", "filtered", None);
    assert!(buffer.0.lock().unwrap().is_empty());
    logger.error(&open_context(), "tag", "line\nbreak", None);
    let text = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    assert_eq!(text.lines().count(), 1);
    assert!(text.contains("level=ERROR"));
    assert!(text.contains("\\n"));
}
