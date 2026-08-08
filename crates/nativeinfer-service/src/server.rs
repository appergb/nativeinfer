use std::future::IntoFuture as _;
use std::io::Write as _;

use crate::ServiceError;
use crate::cli::{ServeArgs, validate_bind};
use crate::http::router;

pub const PROTOCOL_VERSION: &str = "1";
const POST_SIGNAL_DRAIN_DEADLINE: std::time::Duration = std::time::Duration::from_secs(2);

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
    let (shutdown_sender, shutdown_receiver) = tokio::sync::watch::channel(false);
    let signal_task = tokio::spawn(async move {
        shutdown_signal().await;
        let _ = shutdown_sender.send(true);
    });
    let mut server_shutdown = shutdown_receiver.clone();
    let server = axum::serve(listener, router())
        .with_graceful_shutdown(async move {
            wait_for_shutdown(&mut server_shutdown).await;
        })
        .into_future();
    tokio::pin!(server);
    let mut drain_shutdown = shutdown_receiver;

    let outcome = tokio::select! {
        result = &mut server => ServerOutcome::Completed(result),
        _ = wait_for_shutdown(&mut drain_shutdown) => {
            match tokio::time::timeout(POST_SIGNAL_DRAIN_DEADLINE, &mut server).await {
                Ok(result) => ServerOutcome::Completed(result),
                Err(_) => ServerOutcome::DrainTimedOut,
            }
        }
    };
    signal_task.abort();
    let _ = signal_task.await;

    match outcome {
        ServerOutcome::Completed(result) => {
            result.map_err(|source| ServiceError::RuntimeFailed { source })
        }
        ServerOutcome::DrainTimedOut => Ok(()),
    }
}

enum ServerOutcome {
    Completed(std::io::Result<()>),
    DrainTimedOut,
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

        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                tokio::select! {
                    _ = wait_for_signal_result(tokio::signal::ctrl_c()) => {}
                    _ = terminate.recv() => {}
                }
            }
            Err(_) => wait_for_signal_result(tokio::signal::ctrl_c()).await,
        }
    }

    #[cfg(not(unix))]
    {
        wait_for_signal_result(tokio::signal::ctrl_c()).await;
    }
}

async fn wait_for_signal_result<T>(signal: impl std::future::Future<Output = std::io::Result<T>>) {
    if signal.await.is_err() {
        std::future::pending::<()>().await;
    }
}

async fn wait_for_shutdown(receiver: &mut tokio::sync::watch::Receiver<bool>) {
    loop {
        if *receiver.borrow_and_update() {
            return;
        }
        if receiver.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn signal_registration_failure_does_not_trigger_shutdown() {
        let result = tokio::time::timeout(
            Duration::from_millis(20),
            wait_for_signal_result(std::future::ready(Err::<(), _>(std::io::Error::other(
                "registration failed",
            )))),
        )
        .await;

        assert!(result.is_err(), "registration failure must remain pending");
    }
}
