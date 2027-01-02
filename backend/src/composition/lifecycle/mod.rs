use std::{error::Error, fmt, io};

use crate::composition::driver::DriverError;

pub mod driver;
pub mod migration;
pub mod server;

pub use driver::{start as start_drivers, stop as stop_drivers};
pub use migration::apply as apply_migrations;
pub use server::{serve, shutdown_signal};

/// Why an attempt at serving stopped.
#[derive(Debug)]
pub enum LaunchError {
    Signal(io::Error),
    Driver(DriverError),
    Migration(sqlx::migrate::MigrateError),
    Bind(io::Error),
    Serve(io::Error),
    GrpcServe(tonic::transport::Error),
    Stopped,
    ShutdownTimeout,
}

impl fmt::Display for LaunchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Signal(_) => formatter.write_str("could not install shutdown signal handling"),
            Self::Driver(_) => formatter.write_str("could not initialize infrastructure"),
            Self::Migration(_) => formatter.write_str("could not apply schema migrations"),
            Self::Bind(_) => formatter.write_str("could not bind a server listener"),
            Self::Serve(_) => formatter.write_str("HTTP server failed"),
            Self::GrpcServe(_) => formatter.write_str("gRPC server failed"),
            Self::Stopped => formatter.write_str("HTTP server stopped unexpectedly"),
            Self::ShutdownTimeout => formatter.write_str("service shutdown exceeded its deadline"),
        }
    }
}

impl Error for LaunchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Signal(source) | Self::Bind(source) | Self::Serve(source) => Some(source),
            Self::GrpcServe(source) => Some(source),
            Self::Driver(source) => Some(source),
            Self::Migration(source) => Some(source),
            Self::Stopped | Self::ShutdownTimeout => None,
        }
    }
}
