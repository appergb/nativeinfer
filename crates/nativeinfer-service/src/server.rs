use std::{
    future::Future,
    io::Write as _,
    pin::Pin,
    task::{Context, Poll},
};

use axum_server::{AddrListener, Address};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::{TcpListener, TcpStream},
    sync::{OwnedSemaphorePermit, Semaphore, oneshot},
};

use crate::ServiceError;
use crate::cli::{ServeArgs, validate_bind};
use crate::http::router;

pub const PROTOCOL_VERSION: &str = "1";
const POST_SIGNAL_DRAIN_DEADLINE: std::time::Duration = std::time::Duration::from_secs(2);
// This limits initial and keep-alive HTTP/1 header reads before routing begins.
const HEADER_READ_DEADLINE: std::time::Duration = std::time::Duration::from_secs(2);
const MAX_ACTIVE_CONNECTIONS: usize = 32;

#[derive(Clone, Debug)]
struct LimitedAddress(std::net::SocketAddr);

struct LimitedListener {
    listener: TcpListener,
    permits: std::sync::Arc<Semaphore>,
}

impl LimitedListener {
    fn new(listener: TcpListener, max_active_connections: usize) -> Self {
        Self {
            listener,
            permits: std::sync::Arc::new(Semaphore::new(max_active_connections)),
        }
    }
}

struct LimitedStream {
    stream: TcpStream,
    _permit: OwnedSemaphorePermit,
}

impl AsyncRead for LimitedStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_read(cx, buffer)
    }
}

impl AsyncWrite for LimitedStream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.get_mut().stream).poll_write(cx, buffer)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_shutdown(cx)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffers: &[std::io::IoSlice<'_>],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.get_mut().stream).poll_write_vectored(cx, buffers)
    }
}

impl Address for LimitedAddress {
    type Stream = LimitedStream;
    type Listener = LimitedListener;
}

impl AddrListener<LimitedStream, LimitedAddress> for LimitedListener {
    async fn bind_to(address: LimitedAddress) -> std::io::Result<Self> {
        let listener = TcpListener::bind(address.0).await?;
        Ok(Self::new(listener, MAX_ACTIVE_CONNECTIONS))
    }

    async fn accept_stream(&self) -> std::io::Result<(LimitedStream, LimitedAddress)> {
        let permit = self
            .permits
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| std::io::Error::other("connection limiter is unavailable"))?;
        let (stream, address) = self.listener.accept().await?;
        Ok((
            LimitedStream {
                stream,
                _permit: permit,
            },
            LimitedAddress(address),
        ))
    }

    fn get_local_addr(&self) -> std::io::Result<LimitedAddress> {
        self.listener.local_addr().map(LimitedAddress)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StartupGate {
    Active,
    Shutdown,
}

async fn wait_for_startup_gates<L>(
    registration: oneshot::Receiver<std::io::Result<()>>,
    listening: L,
    shutdown: &mut oneshot::Receiver<()>,
) -> std::io::Result<StartupGate>
where
    L: Future<Output = Option<LimitedAddress>>,
{
    tokio::pin!(listening);
    tokio::select! {
        biased;
        _ = &mut *shutdown => return Ok(StartupGate::Shutdown),
        registration = registration => {
            registration
                .map_err(|_| std::io::Error::other("signal registration task ended"))??;
        }
    }

    tokio::select! {
        biased;
        _ = &mut *shutdown => Ok(StartupGate::Shutdown),
        address = &mut listening => {
            address
                .map(|_| StartupGate::Active)
                .ok_or_else(|| std::io::Error::other("server stopped before listening"))
        }
    }
}

enum InitialSignalPoll {
    Registered,
    Received,
}

type SignalTask = (
    tokio::task::JoinHandle<()>,
    oneshot::Receiver<std::io::Result<()>>,
    oneshot::Receiver<()>,
);

async fn poll_signal_registration<F, T>(
    mut signal: Pin<&mut F>,
) -> std::io::Result<InitialSignalPoll>
where
    F: Future<Output = std::io::Result<T>>,
{
    std::future::poll_fn(|context| match signal.as_mut().poll(context) {
        Poll::Pending => Poll::Ready(Ok(InitialSignalPoll::Registered)),
        Poll::Ready(result) => Poll::Ready(result.map(|_| InitialSignalPoll::Received)),
    })
    .await
}

fn request_shutdown(handle: &axum_server::Handle<LimitedAddress>, shutdown: oneshot::Sender<()>) {
    let _ = shutdown.send(());
    handle.graceful_shutdown(Some(POST_SIGNAL_DRAIN_DEADLINE));
}

fn start_signal_task(handle: axum_server::Handle<LimitedAddress>) -> std::io::Result<SignalTask> {
    let (registration_sender, registration_receiver) = oneshot::channel();
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();

    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        let terminate = signal(SignalKind::terminate())?;
        let task = tokio::spawn(async move {
            let ctrl_c = tokio::signal::ctrl_c();
            tokio::pin!(ctrl_c);
            match poll_signal_registration(ctrl_c.as_mut()).await {
                Ok(InitialSignalPoll::Received) => {
                    let _ = registration_sender.send(Ok(()));
                    request_shutdown(&handle, shutdown_sender);
                }
                Ok(InitialSignalPoll::Registered) => {
                    let _ = registration_sender.send(Ok(()));
                    tokio::pin!(terminate);
                    let ctrl_c_received = tokio::select! {
                        result = &mut ctrl_c => result.is_ok(),
                        _ = terminate.recv() => true,
                    };
                    if ctrl_c_received {
                        request_shutdown(&handle, shutdown_sender);
                    } else {
                        terminate.recv().await;
                        request_shutdown(&handle, shutdown_sender);
                    }
                }
                Err(error) => {
                    let _ = registration_sender.send(Err(error));
                }
            }
        });
        Ok((task, registration_receiver, shutdown_receiver))
    }

    #[cfg(not(unix))]
    {
        let task = tokio::spawn(async move {
            let ctrl_c = tokio::signal::ctrl_c();
            tokio::pin!(ctrl_c);
            match poll_signal_registration(ctrl_c.as_mut()).await {
                Ok(InitialSignalPoll::Received) => {
                    let _ = registration_sender.send(Ok(()));
                    request_shutdown(&handle, shutdown_sender);
                }
                Ok(InitialSignalPoll::Registered) => {
                    let _ = registration_sender.send(Ok(()));
                    if ctrl_c.await.is_ok() {
                        request_shutdown(&handle, shutdown_sender);
                    }
                }
                Err(error) => {
                    let _ = registration_sender.send(Err(error));
                }
            }
        });
        Ok((task, registration_receiver, shutdown_receiver))
    }
}

fn runtime_failed() -> ServiceError {
    ServiceError::RuntimeFailed {
        source: std::io::Error::other("server task ended unexpectedly"),
    }
}

async fn await_server(
    server_task: &mut tokio::task::JoinHandle<std::io::Result<()>>,
) -> Result<(), ServiceError> {
    server_task
        .await
        .map_err(|_| runtime_failed())?
        .map_err(|source| ServiceError::RuntimeFailed { source })
}

#[derive(Debug, serde::Serialize)]
/// The sole normal stdout record emitted by a successful `serve` invocation.
///
/// This versioned readiness event describes a loopback base URL. Launchers must use
/// it as the process readiness protocol and must consume logs and errors from
/// stderr instead. Its serialized form is the stable boundary; this Rust type does
/// not promise a stable embeddable SDK API.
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
    let listener =
        std::net::TcpListener::bind(bind).map_err(|source| ServiceError::BindFailed { source })?;
    listener
        .set_nonblocking(true)
        .map_err(|source| ServiceError::BindFailed { source })?;
    let local_addr = listener
        .local_addr()
        .map_err(|source| ServiceError::BindFailed { source })?;
    let listener =
        TcpListener::from_std(listener).map_err(|source| ServiceError::BindFailed { source })?;
    let listener = LimitedListener::new(listener, MAX_ACTIVE_CONNECTIONS);
    let mut server = axum_server::Server::from_listener(listener);
    {
        let mut http1 = server.http_builder().http1();
        http1
            .timer(hyper_util::rt::TokioTimer::new())
            .header_read_timeout(HEADER_READ_DEADLINE)
            .keep_alive(true);
    }
    let handle = axum_server::Handle::new();
    let (signal_task, registration, mut shutdown) = start_signal_task(handle.clone())
        .map_err(|source| ServiceError::RuntimeFailed { source })?;
    let mut server_task = tokio::spawn(
        server
            .http1_only()
            .handle(handle.clone())
            .serve(router().into_make_service()),
    );
    let startup = {
        let startup = wait_for_startup_gates(registration, handle.listening(), &mut shutdown);
        tokio::pin!(startup);
        tokio::select! {
            result = &mut server_task => {
                signal_task.abort();
                let _ = signal_task.await;
                return result
                    .map_err(|_| runtime_failed())?
                    .map_err(|source| ServiceError::RuntimeFailed { source });
            }
            result = &mut startup => result.map_err(|source| ServiceError::RuntimeFailed { source })?,
        }
    };

    let startup = match (startup, shutdown.try_recv()) {
        (StartupGate::Active, Ok(())) => StartupGate::Shutdown,
        (startup, _) => startup,
    };
    if startup == StartupGate::Shutdown {
        let result = await_server(&mut server_task).await;
        signal_task.abort();
        let _ = signal_task.await;
        return result;
    }

    if let Err(error) = write_readiness(local_addr) {
        handle.shutdown();
        let _ = await_server(&mut server_task).await;
        signal_task.abort();
        let _ = signal_task.await;
        return Err(error);
    }

    let result = await_server(&mut server_task).await;
    signal_task.abort();
    let _ = signal_task.await;

    result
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn signal_registration_failure_is_not_a_shutdown_signal() {
        let signal = std::future::ready(Err::<(), _>(std::io::Error::other("registration failed")));
        tokio::pin!(signal);

        assert!(
            poll_signal_registration(signal.as_mut()).await.is_err(),
            "registration failure must not become a received shutdown signal"
        );
    }

    #[tokio::test]
    async fn accepted_connection_limit_waits_for_a_dropped_stream_permit() {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("test listener binds on loopback");
        listener
            .set_nonblocking(true)
            .expect("test listener becomes nonblocking");
        let address = listener.local_addr().expect("test listener has an address");
        let listener =
            tokio::net::TcpListener::from_std(listener).expect("test listener converts to Tokio");
        let listener = LimitedListener::new(listener, 1);

        let _first_client = tokio::net::TcpStream::connect(address)
            .await
            .expect("first test client connects");
        let (first_stream, _) = listener
            .accept_stream()
            .await
            .expect("first stream is accepted");

        let _second_client = tokio::net::TcpStream::connect(address)
            .await
            .expect("second test client connects");
        let second_accept = listener.accept_stream();
        tokio::pin!(second_accept);
        assert!(
            tokio::time::timeout(Duration::from_millis(100), &mut second_accept)
                .await
                .is_err(),
            "the second accept must wait before accepting another socket"
        );

        drop(first_stream);
        let _second_stream = tokio::time::timeout(Duration::from_secs(1), second_accept)
            .await
            .expect("dropping the first stream releases the next accept")
            .expect("second stream accepts after capacity returns");
    }

    #[tokio::test]
    async fn readiness_gate_waits_for_signal_registration_and_active_listener() {
        let (registration_sender, registration_receiver) = tokio::sync::oneshot::channel();
        let (listener_sender, listener_receiver) = tokio::sync::oneshot::channel();
        let (_shutdown_sender, mut shutdown_receiver) = tokio::sync::oneshot::channel();
        let gate = wait_for_startup_gates(
            registration_receiver,
            async move {
                listener_receiver
                    .await
                    .expect("test listener state arrives")
            },
            &mut shutdown_receiver,
        );
        tokio::pin!(gate);

        assert!(
            tokio::time::timeout(Duration::from_millis(20), &mut gate)
                .await
                .is_err(),
            "readiness must not pass before either startup condition"
        );
        registration_sender
            .send(Ok(()))
            .expect("test registration state sends");
        assert!(
            tokio::time::timeout(Duration::from_millis(20), &mut gate)
                .await
                .is_err(),
            "readiness must not pass before the server reports an active listener"
        );
        listener_sender
            .send(Some(LimitedAddress(
                "127.0.0.1:1".parse().expect("test socket address is valid"),
            )))
            .expect("test listener state sends");

        assert!(matches!(
            gate.await.expect("startup gates succeed"),
            StartupGate::Active
        ));
    }

    #[tokio::test]
    async fn readiness_gate_surfaces_signal_registration_failure() {
        let (registration_sender, registration_receiver) = tokio::sync::oneshot::channel();
        let (_listener_sender, listener_receiver) = tokio::sync::oneshot::channel();
        let (_shutdown_sender, mut shutdown_receiver) = tokio::sync::oneshot::channel();
        registration_sender
            .send(Err(std::io::Error::other("registration failed")))
            .expect("test registration error sends");

        let error = wait_for_startup_gates(
            registration_receiver,
            async move {
                listener_receiver
                    .await
                    .expect("test listener state arrives")
            },
            &mut shutdown_receiver,
        )
        .await
        .expect_err("registration failure must prevent readiness");
        assert_eq!(error.kind(), std::io::ErrorKind::Other);
    }
}
