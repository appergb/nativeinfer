use std::io::Write as _;

use crate::ServiceError;
use crate::cli::{ServeArgs, validate_bind};
use crate::http::router;

pub const PROTOCOL_VERSION: &str = "1";

#[derive(Debug, serde::Serialize)]
pub struct ReadinessEvent {
    pub event: &'static str,
    pub protocol_version: &'static str,
    pub base_url: String,
}

pub async fn serve(args: ServeArgs) -> Result<(), ServiceError> {
    let bind = validate_bind(args.bind)?;
    tokio::fs::create_dir_all(args.data_dir)
        .await
        .map_err(|source| ServiceError::DataDirUnavailable { source })?;
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .map_err(|source| ServiceError::BindFailed { source })?;
    let local_addr = listener
        .local_addr()
        .map_err(|source| ServiceError::BindFailed { source })?;
    write_readiness(local_addr)?;
    axum::serve(listener, router())
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|source| ServiceError::RuntimeFailed { source })
}

fn write_readiness(local_addr: std::net::SocketAddr) -> Result<(), ServiceError> {
    let event = ReadinessEvent {
        event: "nativeinfer.ready",
        protocol_version: PROTOCOL_VERSION,
        base_url: format!("http://{local_addr}"),
    };
    let stdout = std::io::stdout();
    let mut stdout = stdout.lock();
    serde_json::to_writer(&mut stdout, &event).map_err(|_| ServiceError::ReadinessWriteFailed)?;
    stdout
        .write_all(b"\n")
        .map_err(|_| ServiceError::ReadinessWriteFailed)?;
    stdout
        .flush()
        .map_err(|_| ServiceError::ReadinessWriteFailed)
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        let mut terminate = signal(SignalKind::terminate()).ok();
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = wait_for_terminate(&mut terminate) => {}
        }
    }

    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

#[cfg(unix)]
async fn wait_for_terminate(signal: &mut Option<tokio::signal::unix::Signal>) {
    if let Some(signal) = signal {
        signal.recv().await;
    } else {
        std::future::pending::<()>().await;
    }
}
