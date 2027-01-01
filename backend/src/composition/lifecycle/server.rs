use std::{future::Future, io, net::SocketAddr, sync::Arc, time::Duration};

use axum::Router;
use tokio::{net::TcpListener, sync::watch, time::timeout};

use crate::{
    composition::startup_context,
    domain::{contracts::utility::Logger, models::logger::Meta},
};

use super::LaunchError;

/// Bind the listener and serve until the shutdown future resolves.
pub async fn serve(
    addr: SocketAddr,
    drain_timeout: Duration,
    logger: Arc<dyn Logger>,
    router: Router,
    shutdown: impl Future<Output = Result<(), io::Error>> + Send + 'static,
) -> Result<(), LaunchError> {
    let listener = TcpListener::bind(addr).await.map_err(LaunchError::Bind)?;
    let addr = listener.local_addr().map_err(LaunchError::Bind)?;

    logger.info(
        &startup_context(),
        "composition/listeners",
        "http listener bound",
        Some(&Meta::from([("http_addr".into(), addr.to_string().into())])),
    );

    // Axum drains when this watch flips, so the signal future stays in this
    // function where its outcome can still be reported.
    let (drain, mut draining) = watch::channel(());
    let server = axum::serve(listener, router).with_graceful_shutdown(async move {
        let _ = draining.changed().await;
    });
    let mut server = tokio::spawn(server.into_future());

    tokio::pin!(shutdown);
    let signal = tokio::select! {
        result = &mut server => return joined(result),
        signal = &mut shutdown => signal,
    };

    let _ = drain.send(());

    match timeout(drain_timeout, &mut server).await {
        Ok(result) => {
            joined(result)?;
            signal.map_err(LaunchError::Signal)
        }
        Err(_) => {
            server.abort();
            Err(LaunchError::ShutdownTimeout)
        }
    }
}

fn joined(
    result: Result<Result<(), io::Error>, tokio::task::JoinError>,
) -> Result<(), LaunchError> {
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(source)) => Err(LaunchError::Serve(source)),
        Err(_) => Err(LaunchError::Stopped),
    }
}

/// Resolve when the process receives Ctrl-C (or SIGTERM on Unix).
pub async fn shutdown_signal() -> Result<(), io::Error> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        let mut terminate = signal(SignalKind::terminate())?;
        tokio::select! {
            result = tokio::signal::ctrl_c() => result,
            _ = terminate.recv() => Ok(()),
        }
    }

    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c().await
    }
}
