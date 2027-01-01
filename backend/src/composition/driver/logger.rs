use std::{io, sync::Arc};

use crate::{
    domain::{contracts::utility::Logger, models::AppEnv},
    infrastructure::utility::logger::WriterLogger,
};

/// Structured stdout logger driven by the configured format and level.
pub fn build(env: &AppEnv) -> Arc<dyn Logger> {
    Arc::new(WriterLogger::new(
        io::stdout(),
        env.logger_format,
        env.logger_level,
    ))
}
