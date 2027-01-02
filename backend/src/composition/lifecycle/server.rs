use std::{future::Future, io, net::SocketAddr, sync::Arc, time::Duration};

use axum::Router;
use tokio::{net::TcpListener, sync::watch, time::timeout};
use tokio_stream::wrappers::TcpListenerStream;

use crate::{
    composition::startup_context,
    domain::{contracts::utility::Logger, models::logger::Meta},
    presentation::grpc::GrpcService,
};

use super::LaunchError;

/// Bind both listeners and serve HTTP and gRPC until the shutdown future resolves.
pub async fn serve(
    http_addr: SocketAddr,
    grpc_addr: SocketAddr,
    drain_timeout: Duration,
    logger: Arc<dyn Logger>,
    http_router: Router,
    grpc_service: GrpcService,
    shutdown: impl Future<Output = Result<(), io::Error>> + Send + 'static,
) -> Result<(), LaunchError> {
    let http_listener = TcpListener::bind(http_addr)
        .await
        .map_err(LaunchError::Bind)?;
    let http_addr = http_listener.local_addr().map_err(LaunchError::Bind)?;
    let grpc_listener = TcpListener::bind(grpc_addr)
        .await
        .map_err(LaunchError::Bind)?;
    let grpc_addr = grpc_listener.local_addr().map_err(LaunchError::Bind)?;

    logger.info(
        &startup_context(),
        "composition/listeners",
        "http listener bound",
        Some(&Meta::from([(
            "http_addr".into(),
            http_addr.to_string().into(),
        )])),
    );
    logger.info(
        &startup_context(),
        "composition/listeners",
        "grpc listener bound",
        Some(&Meta::from([(
            "grpc_addr".into(),
            grpc_addr.to_string().into(),
        )])),
    );

    let (drain, draining) = watch::channel(());
    let mut http_draining = draining.clone();
    let mut grpc_draining = draining;

    let mut http = tokio::spawn(async move {
        axum::serve(http_listener, http_router)
            .with_graceful_shutdown(async move {
                let _ = http_draining.changed().await;
            })
            .await
    });
    let mut grpc = tokio::spawn(async move {
        tonic::transport::Server::builder()
            .serve_with_incoming_shutdown(
                grpc_service,
                TcpListenerStream::new(grpc_listener),
                async move {
                    let _ = grpc_draining.changed().await;
                },
            )
            .await
    });

    tokio::pin!(shutdown);
    enum Stage {
        Http(Result<io::Result<()>, tokio::task::JoinError>),
        Grpc(Result<Result<(), tonic::transport::Error>, tokio::task::JoinError>),
        Signal(Result<(), io::Error>),
    }
    let stage = tokio::select! {
        result = &mut http => Stage::Http(result),
        result = &mut grpc => Stage::Grpc(result),
        signal = &mut shutdown => Stage::Signal(signal),
    };

    let _ = drain.send(());

    match stage {
        Stage::Http(result) => {
            let grpc_result = timeout(drain_timeout, &mut grpc).await;
            joined_http(result)?;
            joined_grpc_timeout(grpc_result)?;
            Ok(())
        }
        Stage::Grpc(result) => {
            let http_result = timeout(drain_timeout, &mut http).await;
            joined_grpc(result)?;
            joined_http_timeout(http_result)?;
            Ok(())
        }
        Stage::Signal(signal) => {
            let drained = timeout(drain_timeout, async {
                let (http_result, grpc_result) = tokio::join!(&mut http, &mut grpc);
                (http_result, grpc_result)
            })
            .await;
            match drained {
                Ok((http_result, grpc_result)) => {
                    joined_http(http_result)?;
                    joined_grpc(grpc_result)?;
                    signal.map_err(LaunchError::Signal)
                }
                Err(_) => {
                    http.abort();
                    grpc.abort();
                    Err(LaunchError::ShutdownTimeout)
                }
            }
        }
    }
}

fn joined_http(result: Result<io::Result<()>, tokio::task::JoinError>) -> Result<(), LaunchError> {
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(source)) => Err(LaunchError::Serve(source)),
        Err(_) => Err(LaunchError::Stopped),
    }
}

fn joined_http_timeout(
    result: Result<Result<io::Result<()>, tokio::task::JoinError>, tokio::time::error::Elapsed>,
) -> Result<(), LaunchError> {
    match result {
        Ok(result) => joined_http(result),
        Err(_) => Err(LaunchError::ShutdownTimeout),
    }
}

fn joined_grpc(
    result: Result<Result<(), tonic::transport::Error>, tokio::task::JoinError>,
) -> Result<(), LaunchError> {
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(source)) => Err(LaunchError::GrpcServe(source)),
        Err(_) => Err(LaunchError::Stopped),
    }
}

fn joined_grpc_timeout(
    result: Result<
        Result<Result<(), tonic::transport::Error>, tokio::task::JoinError>,
        tokio::time::error::Elapsed,
    >,
) -> Result<(), LaunchError> {
    match result {
        Ok(result) => joined_grpc(result),
        Err(_) => Err(LaunchError::ShutdownTimeout),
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
