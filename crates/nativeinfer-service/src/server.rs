use std::{
    future::Future,
    io::Write as _,
    pin::Pin,
    sync::{Arc, Mutex},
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
    #[cfg(test)]
    accepted_count: std::sync::atomic::AtomicUsize,
}

impl LimitedListener {
    fn new(listener: TcpListener, max_active_connections: usize) -> Self {
        Self {
            listener,
            permits: std::sync::Arc::new(Semaphore::new(max_active_connections)),
            #[cfg(test)]
            accepted_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    #[cfg(test)]
    fn accepted_count(&self) -> usize {
        self.accepted_count
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    #[cfg(test)]
    fn available_permits(&self) -> usize {
        self.permits.available_permits()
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
        #[cfg(test)]
        self.accepted_count
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReadinessShutdownState {
    Pending,
    ReadyCommitted,
    ShutdownReserved,
    Shutdown,
}

/// Serializes the externally visible readiness commit with signal-driven shutdown.
///
/// A shutdown reservation wins over a readiness commit which has not yet entered the
/// critical section. Once readiness enters the critical section, its complete
/// write/newline/flush callback runs before a shutdown transition can complete.
#[derive(Clone, Debug)]
struct ReadinessShutdownCoordinator {
    state: Arc<Mutex<ReadinessShutdownState>>,
}

impl ReadinessShutdownCoordinator {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(ReadinessShutdownState::Pending)),
        }
    }

    fn reserve_shutdown_transition(&self) -> std::io::Result<()> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| std::io::Error::other("server startup coordination failed"))?;
        *state = ReadinessShutdownState::ShutdownReserved;
        Ok(())
    }

    fn finish_shutdown_transition(&self) -> std::io::Result<()> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| std::io::Error::other("server startup coordination failed"))?;
        *state = ReadinessShutdownState::Shutdown;
        Ok(())
    }

    fn transition_to_shutdown(&self) -> std::io::Result<()> {
        self.reserve_shutdown_transition()?;
        self.finish_shutdown_transition()
    }

    fn commit_readiness<R>(&self, write_ready: R) -> Result<StartupGate, ServiceError>
    where
        R: FnOnce() -> Result<(), ServiceError>,
    {
        let mut state = self.state.lock().map_err(|_| ServiceError::RuntimeFailed {
            source: std::io::Error::other("server startup coordination failed"),
        })?;
        if matches!(
            *state,
            ReadinessShutdownState::ShutdownReserved | ReadinessShutdownState::Shutdown
        ) {
            return Ok(StartupGate::Shutdown);
        }

        write_ready()?;
        *state = ReadinessShutdownState::ReadyCommitted;
        Ok(StartupGate::Active)
    }
}

struct ShutdownSignal {
    receiver: oneshot::Receiver<()>,
    coordinator: ReadinessShutdownCoordinator,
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
        registration = registration => {
            registration
                .map_err(|_| std::io::Error::other("signal registration task ended"))??;
        }
        shutdown = &mut *shutdown => {
            return shutdown
                .map(|()| StartupGate::Shutdown)
                .map_err(|_| std::io::Error::other("signal task ended before startup"));
        }
    }

    tokio::select! {
        biased;
        shutdown = &mut *shutdown => shutdown
            .map(|()| StartupGate::Shutdown)
            .map_err(|_| std::io::Error::other("signal task ended before startup")),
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

fn request_shutdown(
    handle: &axum_server::Handle<LimitedAddress>,
    shutdown: oneshot::Sender<()>,
    coordinator: &ReadinessShutdownCoordinator,
) {
    let _ = coordinator.transition_to_shutdown();
    let _ = shutdown.send(());
    handle.graceful_shutdown(Some(POST_SIGNAL_DRAIN_DEADLINE));
}

fn start_signal_task(
    handle: axum_server::Handle<LimitedAddress>,
    coordinator: ReadinessShutdownCoordinator,
) -> std::io::Result<SignalTask> {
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
                    request_shutdown(&handle, shutdown_sender, &coordinator);
                }
                Ok(InitialSignalPoll::Registered) => {
                    let _ = registration_sender.send(Ok(()));
                    tokio::pin!(terminate);
                    let ctrl_c_received = tokio::select! {
                        result = &mut ctrl_c => result.is_ok(),
                        _ = terminate.recv() => true,
                    };
                    if ctrl_c_received {
                        request_shutdown(&handle, shutdown_sender, &coordinator);
                    } else {
                        terminate.recv().await;
                        request_shutdown(&handle, shutdown_sender, &coordinator);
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
                    request_shutdown(&handle, shutdown_sender, &coordinator);
                }
                Ok(InitialSignalPoll::Registered) => {
                    let _ = registration_sender.send(Ok(()));
                    if ctrl_c.await.is_ok() {
                        request_shutdown(&handle, shutdown_sender, &coordinator);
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

async fn cleanup_started_tasks(
    handle: &axum_server::Handle<LimitedAddress>,
    server_task: &mut tokio::task::JoinHandle<std::io::Result<()>>,
    signal_task: &mut tokio::task::JoinHandle<()>,
) {
    handle.shutdown();
    server_task.abort();
    signal_task.abort();
    let _ = server_task.await;
    let _ = signal_task.await;
}

async fn serve_started<L, R>(
    handle: axum_server::Handle<LimitedAddress>,
    mut server_task: tokio::task::JoinHandle<std::io::Result<()>>,
    mut signal_task: tokio::task::JoinHandle<()>,
    registration: oneshot::Receiver<std::io::Result<()>>,
    mut shutdown: ShutdownSignal,
    listening: L,
    write_ready: R,
) -> Result<(), ServiceError>
where
    L: Future<Output = Option<LimitedAddress>>,
    R: FnOnce() -> Result<(), ServiceError>,
{
    let startup = {
        let startup = wait_for_startup_gates(registration, listening, &mut shutdown.receiver);
        tokio::pin!(startup);
        tokio::select! {
            result = &mut server_task => {
                signal_task.abort();
                let _ = signal_task.await;
                return result
                    .map_err(|_| runtime_failed())?
                    .map_err(|source| ServiceError::RuntimeFailed { source });
            }
            result = &mut startup => match result {
                Ok(startup) => startup,
                Err(source) => {
                    cleanup_started_tasks(&handle, &mut server_task, &mut signal_task).await;
                    return Err(ServiceError::RuntimeFailed { source });
                }
            },
        }
    };

    let startup = match startup {
        StartupGate::Shutdown => StartupGate::Shutdown,
        StartupGate::Active => match shutdown.coordinator.commit_readiness(write_ready) {
            Ok(startup) => startup,
            Err(error) => {
                cleanup_started_tasks(&handle, &mut server_task, &mut signal_task).await;
                return Err(error);
            }
        },
    };
    if startup == StartupGate::Shutdown {
        let result = await_server(&mut server_task).await;
        signal_task.abort();
        let _ = signal_task.await;
        return result;
    }

    let result = tokio::select! {
        biased;
        result = &mut server_task => result
            .map_err(|_| runtime_failed())?
            .map_err(|source| ServiceError::RuntimeFailed { source }),
        shutdown_result = &mut shutdown.receiver => match shutdown_result {
            Ok(()) => await_server(&mut server_task).await,
            Err(_) => {
                cleanup_started_tasks(&handle, &mut server_task, &mut signal_task).await;
                return Err(ServiceError::RuntimeFailed {
                    source: std::io::Error::other("signal task ended after readiness"),
                });
            }
        },
    };
    signal_task.abort();
    let _ = signal_task.await;

    result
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
    let coordinator = ReadinessShutdownCoordinator::new();
    let (signal_task, registration, shutdown) =
        start_signal_task(handle.clone(), coordinator.clone())
            .map_err(|source| ServiceError::RuntimeFailed { source })?;
    let server_task = tokio::spawn(
        server
            .http1_only()
            .handle(handle.clone())
            .serve(router().into_make_service()),
    );
    let listening_handle = handle.clone();
    serve_started(
        handle,
        server_task,
        signal_task,
        registration,
        ShutdownSignal {
            receiver: shutdown,
            coordinator,
        },
        async move { listening_handle.listening().await },
        || write_readiness(local_addr),
    )
    .await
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
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    use std::time::Duration;

    use super::*;

    struct DropNotifier(Option<oneshot::Sender<()>>);

    impl Drop for DropNotifier {
        fn drop(&mut self) {
            if let Some(sender) = self.0.take() {
                let _ = sender.send(());
            }
        }
    }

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
    async fn accepted_connection_limit_holds_exactly_32_streams_before_accepting_the_33rd() {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("test listener binds on loopback");
        listener
            .set_nonblocking(true)
            .expect("test listener becomes nonblocking");
        let address = listener.local_addr().expect("test listener has an address");
        let listener =
            tokio::net::TcpListener::from_std(listener).expect("test listener converts to Tokio");
        let listener = LimitedListener::new(listener, MAX_ACTIVE_CONNECTIONS);
        let mut clients = Vec::with_capacity(MAX_ACTIVE_CONNECTIONS + 1);
        let mut streams = Vec::with_capacity(MAX_ACTIVE_CONNECTIONS);

        for _ in 0..MAX_ACTIVE_CONNECTIONS {
            clients.push(
                tokio::net::TcpStream::connect(address)
                    .await
                    .expect("test client connects"),
            );
            streams.push(
                tokio::time::timeout(Duration::from_secs(1), listener.accept_stream())
                    .await
                    .expect("each of the first 32 streams is accepted")
                    .expect("each accepted stream is valid"),
            );
        }
        assert_eq!(
            listener.accepted_count(),
            MAX_ACTIVE_CONNECTIONS,
            "all 32 streams must have reached the application accept loop"
        );
        assert_eq!(
            listener.available_permits(),
            0,
            "all 32 accepted streams must retain their permits"
        );

        clients.push(
            tokio::net::TcpStream::connect(address)
                .await
                .expect("33rd test client connects"),
        );
        let thirty_third_accept = listener.accept_stream();
        tokio::pin!(thirty_third_accept);
        assert!(
            tokio::time::timeout(Duration::from_millis(100), &mut thirty_third_accept)
                .await
                .is_err(),
            "the 33rd accept must remain pending while all permits are held"
        );
        assert_eq!(
            listener.accepted_count(),
            MAX_ACTIVE_CONNECTIONS,
            "the 33rd TCP stream must not reach accept before a permit is free"
        );

        drop(streams.pop().expect("one accepted stream is retained"));
        let _thirty_third_stream =
            tokio::time::timeout(Duration::from_secs(1), thirty_third_accept)
                .await
                .expect("33rd accept completes after a stream releases its permit")
                .expect("33rd accepted stream is valid");
        assert_eq!(
            listener.accepted_count(),
            MAX_ACTIVE_CONNECTIONS + 1,
            "the 33rd stream is observed only after capacity returns"
        );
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
    async fn readiness_gate_surfaces_signal_registration_failure_when_shutdown_sender_drops() {
        let (registration_sender, registration_receiver) = tokio::sync::oneshot::channel();
        let (_listener_sender, listener_receiver) = tokio::sync::oneshot::channel();
        let (shutdown_sender, mut shutdown_receiver) = tokio::sync::oneshot::channel();
        registration_sender
            .send(Err(std::io::Error::other("registration failed")))
            .expect("test registration error sends");
        drop(shutdown_sender);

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
        assert_eq!(error.to_string(), "registration failed");
    }

    async fn spawn_started_server(
        listener: std::net::TcpListener,
    ) -> (
        std::net::SocketAddr,
        axum_server::Handle<LimitedAddress>,
        tokio::task::JoinHandle<std::io::Result<()>>,
    ) {
        let address = listener.local_addr().expect("test listener has an address");
        listener
            .set_nonblocking(true)
            .expect("test listener becomes nonblocking");
        let listener = TcpListener::from_std(listener).expect("test listener converts to Tokio");
        let server = axum_server::Server::from_listener(LimitedListener::new(
            listener,
            MAX_ACTIVE_CONNECTIONS,
        ));
        let handle = axum_server::Handle::new();
        let server_task = tokio::spawn(
            server
                .http1_only()
                .handle(handle.clone())
                .serve(router().into_make_service()),
        );
        tokio::time::timeout(Duration::from_secs(1), handle.listening())
            .await
            .expect("server reaches its active listener")
            .expect("server listener is active");
        (address, handle, server_task)
    }

    fn spawn_pending_signal_task(
        registration_sender: oneshot::Sender<std::io::Result<()>>,
        shutdown_sender: oneshot::Sender<()>,
        stopped_sender: oneshot::Sender<()>,
    ) -> tokio::task::JoinHandle<()> {
        let notifier = DropNotifier(Some(stopped_sender));
        tokio::spawn(async move {
            let _notifier = notifier;
            registration_sender
                .send(Ok(()))
                .expect("test registration completion sends");
            let _shutdown_sender = shutdown_sender;
            std::future::pending::<()>().await;
        })
    }

    #[tokio::test]
    async fn registration_error_with_dropped_shutdown_sender_cleans_started_server() {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("test listener binds on loopback");
        let (address, handle, server_task) = spawn_started_server(listener).await;
        let (registration_sender, registration) = oneshot::channel();
        let (shutdown_sender, shutdown) = oneshot::channel();
        let (stopped_sender, stopped) = oneshot::channel();
        let notifier = DropNotifier(Some(stopped_sender));
        let signal_task = tokio::spawn(async move {
            let _notifier = notifier;
            registration_sender
                .send(Err(std::io::Error::other("registration failed")))
                .expect("test registration error sends");
            drop(shutdown_sender);
        });
        let readiness_written = Arc::new(AtomicBool::new(false));
        let readiness_observer = Arc::clone(&readiness_written);

        let result = tokio::time::timeout(
            Duration::from_secs(1),
            serve_started(
                handle,
                server_task,
                signal_task,
                registration,
                ShutdownSignal {
                    receiver: shutdown,
                    coordinator: ReadinessShutdownCoordinator::new(),
                },
                std::future::ready(Some(LimitedAddress(address))),
                move || {
                    readiness_observer.store(true, Ordering::SeqCst);
                    Ok(())
                },
            ),
        )
        .await
        .expect("registration failure must not hang")
        .expect_err("registration failure is a runtime failure");

        let ServiceError::RuntimeFailed { source } = result else {
            panic!("registration failure remains a runtime failure");
        };
        assert_eq!(source.kind(), std::io::ErrorKind::Other);
        assert_eq!(source.to_string(), "registration failed");
        assert!(
            !readiness_written.load(Ordering::SeqCst),
            "a failed startup must not emit readiness"
        );
        tokio::time::timeout(Duration::from_secs(1), stopped)
            .await
            .expect("failed startup waits for the signal task")
            .expect("signal task drop is observed");
        std::net::TcpListener::bind(address)
            .expect("cleanup releases the started server loopback port immediately");
    }

    #[tokio::test]
    async fn missing_listening_notification_cleans_started_server() {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("test listener binds on loopback");
        let (address, handle, server_task) = spawn_started_server(listener).await;
        let (registration_sender, registration) = oneshot::channel();
        let (shutdown_sender, shutdown) = oneshot::channel();
        let signal_task = tokio::spawn(async move {
            registration_sender
                .send(Ok(()))
                .expect("test registration completion sends");
            let _shutdown_sender = shutdown_sender;
            std::future::pending::<()>().await;
        });

        let result = tokio::time::timeout(
            Duration::from_secs(1),
            serve_started(
                handle,
                server_task,
                signal_task,
                registration,
                ShutdownSignal {
                    receiver: shutdown,
                    coordinator: ReadinessShutdownCoordinator::new(),
                },
                std::future::ready(None),
                || Ok(()),
            ),
        )
        .await
        .expect("missing listening notification must not hang")
        .expect_err("missing listening notification is a runtime failure");

        assert!(matches!(result, ServiceError::RuntimeFailed { .. }));
        std::net::TcpListener::bind(address)
            .expect("shared startup cleanup releases the started loopback port immediately");
    }

    #[tokio::test]
    async fn early_server_exit_awaits_the_signal_task() {
        let handle = axum_server::Handle::new();
        let (registration_sender, registration) = oneshot::channel();
        let (shutdown_sender, shutdown) = oneshot::channel();
        let (stopped_sender, stopped) = oneshot::channel();
        let notifier = DropNotifier(Some(stopped_sender));
        let signal_task = tokio::spawn(async move {
            let _notifier = notifier;
            let _registration_sender = registration_sender;
            let _shutdown_sender = shutdown_sender;
            std::future::pending::<()>().await;
        });
        let server_task = tokio::spawn(async { Ok(()) });

        tokio::time::timeout(
            Duration::from_secs(1),
            serve_started(
                handle,
                server_task,
                signal_task,
                registration,
                ShutdownSignal {
                    receiver: shutdown,
                    coordinator: ReadinessShutdownCoordinator::new(),
                },
                std::future::pending(),
                || Ok(()),
            ),
        )
        .await
        .expect("early server exit must not hang")
        .expect("a clean server exit remains clean");
        tokio::time::timeout(Duration::from_secs(1), stopped)
            .await
            .expect("signal task is awaited after early server exit")
            .expect("signal task drop is observed");
    }

    #[tokio::test]
    async fn pre_ready_shutdown_skips_readiness_and_releases_the_listener() {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("test listener binds on loopback");
        let (address, handle, server_task) = spawn_started_server(listener).await;
        let (registration_sender, registration) = oneshot::channel();
        let (shutdown_sender, shutdown) = oneshot::channel();
        let signal_handle = handle.clone();
        let coordinator = ReadinessShutdownCoordinator::new();
        let signal_coordinator = coordinator.clone();
        let signal_task = tokio::spawn(async move {
            registration_sender
                .send(Ok(()))
                .expect("test registration completion sends");
            signal_coordinator
                .transition_to_shutdown()
                .expect("test signal transitions through the production coordinator");
            shutdown_sender
                .send(())
                .expect("startup gate retains the shutdown receiver until the signal is sent");
            signal_handle.graceful_shutdown(Some(POST_SIGNAL_DRAIN_DEADLINE));
        });
        let readiness_written = Arc::new(AtomicBool::new(false));
        let readiness_observer = Arc::clone(&readiness_written);

        tokio::time::timeout(
            Duration::from_secs(1),
            serve_started(
                handle,
                server_task,
                signal_task,
                registration,
                ShutdownSignal {
                    receiver: shutdown,
                    coordinator,
                },
                std::future::ready(Some(LimitedAddress(address))),
                move || {
                    readiness_observer.store(true, Ordering::SeqCst);
                    Ok(())
                },
            ),
        )
        .await
        .expect("pre-ready shutdown must not hang")
        .expect("pre-ready shutdown exits the server cleanly");

        assert!(
            !readiness_written.load(Ordering::SeqCst),
            "pre-ready shutdown must not emit readiness"
        );
        std::net::TcpListener::bind(address)
            .expect("pre-ready shutdown releases the loopback listener");
    }

    #[test]
    fn shutdown_after_the_old_empty_poll_must_not_invoke_readiness_callback() {
        let coordinator = ReadinessShutdownCoordinator::new();
        coordinator
            .reserve_shutdown_transition()
            .expect("signal reserves shutdown through the production coordinator");
        let state_lock = coordinator
            .state
            .lock()
            .expect("test retains the production coordination lock");
        let shutdown_coordinator = coordinator.clone();
        let (queued_sender, queued_receiver) = std::sync::mpsc::channel();
        let shutdown_task = std::thread::spawn(move || {
            queued_sender
                .send(())
                .expect("test observes the queued shutdown transition before it can finish");
            shutdown_coordinator
                .finish_shutdown_transition()
                .expect("signal finishes shutdown after the coordination point releases");
        });

        queued_receiver
            .recv()
            .expect("shutdown transition queues before readiness commits");
        drop(state_lock);
        shutdown_task
            .join()
            .expect("shutdown transition thread does not panic");

        let readiness_calls = std::sync::atomic::AtomicUsize::new(0);
        let result = coordinator
            .commit_readiness(|| {
                readiness_calls.fetch_add(1, Ordering::SeqCst);
                Ok(())
            })
            .expect("shutdown winner does not fail readiness coordination");

        assert_eq!(result, StartupGate::Shutdown);
        assert_eq!(
            readiness_calls.load(Ordering::SeqCst),
            0,
            "mutation captured: a shutdown transition queued after the old Empty poll must win before readiness commits"
        );
    }

    #[test]
    fn readiness_commit_finishes_write_and_flush_before_shutdown_transition() {
        let coordinator = ReadinessShutdownCoordinator::new();
        let (write_started_sender, write_started_receiver) = std::sync::mpsc::channel();
        let (finish_write_sender, finish_write_receiver) = std::sync::mpsc::channel();
        let write_finished = Arc::new(AtomicBool::new(false));
        let readiness_coordinator = coordinator.clone();
        let write_finished_by_readiness = Arc::clone(&write_finished);
        let readiness_task = std::thread::spawn(move || {
            readiness_coordinator.commit_readiness(|| {
                write_started_sender
                    .send(())
                    .expect("test observes the write and flush closure while it holds the lock");
                finish_write_receiver
                    .recv()
                    .expect("test releases the complete write and flush closure");
                write_finished_by_readiness.store(true, Ordering::SeqCst);
                Ok(())
            })
        });
        write_started_receiver
            .recv()
            .expect("readiness write and flush closure enters the production coordinator");

        let barrier = Arc::new(std::sync::Barrier::new(2));
        let shutdown_coordinator = coordinator.clone();
        let shutdown_barrier = Arc::clone(&barrier);
        let write_finished_by_shutdown = Arc::clone(&write_finished);
        let (shutdown_finished_sender, shutdown_finished_receiver) = std::sync::mpsc::channel();
        let shutdown_task = std::thread::spawn(move || {
            shutdown_barrier.wait();
            let transition = shutdown_coordinator.transition_to_shutdown();
            shutdown_finished_sender
                .send((
                    transition,
                    write_finished_by_shutdown.load(Ordering::SeqCst),
                ))
                .expect("test observes shutdown after the transition completes");
        });

        barrier.wait();
        finish_write_sender
            .send(())
            .expect("test releases readiness after shutdown begins its transition");
        assert_eq!(
            readiness_task
                .join()
                .expect("readiness thread does not panic")
                .expect("readiness commit succeeds"),
            StartupGate::Active
        );
        let (transition, write_was_finished) = shutdown_finished_receiver
            .recv()
            .expect("shutdown transition completes after readiness commits");
        transition.expect("shutdown transition succeeds");
        shutdown_task
            .join()
            .expect("shutdown thread does not panic");
        assert!(
            write_was_finished,
            "the shutdown transition cannot complete before write, newline, and flush finish"
        );
    }

    #[tokio::test]
    async fn closed_signal_task_after_readiness_returns_runtime_failure_and_cleans_up() {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("test listener binds on loopback");
        let (address, handle, server_task) = spawn_started_server(listener).await;
        let (registration_sender, registration) = oneshot::channel();
        let (shutdown_sender, shutdown) = oneshot::channel();
        let (close_signal_sender, close_signal_receiver) = oneshot::channel();
        let signal_task = tokio::spawn(async move {
            registration_sender
                .send(Ok(()))
                .expect("test registration completion sends");
            close_signal_receiver
                .await
                .expect("readiness commit releases the test signal task");
            drop(shutdown_sender);
        });

        let error = tokio::time::timeout(
            Duration::from_secs(1),
            serve_started(
                handle,
                server_task,
                signal_task,
                registration,
                ShutdownSignal {
                    receiver: shutdown,
                    coordinator: ReadinessShutdownCoordinator::new(),
                },
                std::future::ready(Some(LimitedAddress(address))),
                move || {
                    close_signal_sender
                        .send(())
                        .expect("readiness closure releases the signal task after committing");
                    Ok(())
                },
            ),
        )
        .await
        .expect("closed signal task must not hang")
        .expect_err("closed signal task is a runtime failure");

        assert!(matches!(error, ServiceError::RuntimeFailed { .. }));
        std::net::TcpListener::bind(address)
            .expect("closed signal task cleanup releases the loopback listener");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn completed_server_result_wins_when_shutdown_receiver_is_already_closed() {
        for _ in 0..32 {
            let (registration_sender, registration) = oneshot::channel();
            registration_sender
                .send(Ok(()))
                .expect("test signal registration is complete");
            let (shutdown_sender, shutdown) = oneshot::channel();
            let (finish_server_sender, finish_server_receiver) = oneshot::channel();
            let server_task = tokio::spawn(async move {
                finish_server_receiver
                    .await
                    .expect("readiness releases the test server");
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "original server failure",
                ))
            });
            let server_abort_handle = server_task.abort_handle();
            let signal_task = tokio::spawn(std::future::pending());

            let error = serve_started(
                axum_server::Handle::new(),
                server_task,
                signal_task,
                registration,
                ShutdownSignal {
                    receiver: shutdown,
                    coordinator: ReadinessShutdownCoordinator::new(),
                },
                std::future::ready(Some(LimitedAddress(
                    "127.0.0.1:1".parse().expect("test socket address is valid"),
                ))),
                move || {
                    finish_server_sender
                        .send(())
                        .expect("readiness releases the test server exactly once");
                    while !server_abort_handle.is_finished() {
                        std::thread::yield_now();
                    }
                    drop(shutdown_sender);
                    Ok(())
                },
            )
            .await
            .expect_err("the original server failure is returned");

            let ServiceError::RuntimeFailed { source } = error else {
                panic!("server failure remains a runtime failure");
            };
            assert_eq!(source.kind(), std::io::ErrorKind::PermissionDenied);
            assert_eq!(source.to_string(), "original server failure");
        }
    }

    #[tokio::test]
    async fn readiness_write_failure_awaits_started_tasks_and_releases_the_listener() {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("test listener binds on loopback");
        let (address, handle, server_task) = spawn_started_server(listener).await;
        let (registration_sender, registration) = oneshot::channel();
        let (shutdown_sender, shutdown) = oneshot::channel();
        let (stopped_sender, stopped) = oneshot::channel();
        let signal_task =
            spawn_pending_signal_task(registration_sender, shutdown_sender, stopped_sender);

        let error = tokio::time::timeout(
            Duration::from_secs(1),
            serve_started(
                handle,
                server_task,
                signal_task,
                registration,
                ShutdownSignal {
                    receiver: shutdown,
                    coordinator: ReadinessShutdownCoordinator::new(),
                },
                std::future::ready(Some(LimitedAddress(address))),
                || Err(ServiceError::ReadinessWriteFailed),
            ),
        )
        .await
        .expect("readiness write failure must not hang")
        .expect_err("readiness write failure returns its stable error");

        assert!(matches!(error, ServiceError::ReadinessWriteFailed));
        tokio::time::timeout(Duration::from_secs(1), stopped)
            .await
            .expect("signal task is awaited after readiness write failure")
            .expect("signal task drop is observed");
        std::net::TcpListener::bind(address)
            .expect("readiness write cleanup releases the loopback listener");
    }

    #[tokio::test]
    async fn normal_server_exit_awaits_the_signal_task() {
        let listener =
            std::net::TcpListener::bind("127.0.0.1:0").expect("test listener binds on loopback");
        let (address, handle, server_task) = spawn_started_server(listener).await;
        let (registration_sender, registration) = oneshot::channel();
        let (shutdown_sender, shutdown) = oneshot::channel();
        let (stopped_sender, stopped) = oneshot::channel();
        let signal_task =
            spawn_pending_signal_task(registration_sender, shutdown_sender, stopped_sender);
        let ready_handle = handle.clone();
        let readiness_written = Arc::new(AtomicBool::new(false));
        let readiness_observer = Arc::clone(&readiness_written);

        tokio::time::timeout(
            Duration::from_secs(1),
            serve_started(
                handle,
                server_task,
                signal_task,
                registration,
                ShutdownSignal {
                    receiver: shutdown,
                    coordinator: ReadinessShutdownCoordinator::new(),
                },
                std::future::ready(Some(LimitedAddress(address))),
                move || {
                    readiness_observer.store(true, Ordering::SeqCst);
                    ready_handle.shutdown();
                    Ok(())
                },
            ),
        )
        .await
        .expect("normal server exit must not hang")
        .expect("normal server exit remains clean");

        assert!(
            readiness_written.load(Ordering::SeqCst),
            "normal exit writes readiness before the server finishes"
        );
        tokio::time::timeout(Duration::from_secs(1), stopped)
            .await
            .expect("signal task is awaited after normal server exit")
            .expect("signal task drop is observed");
        std::net::TcpListener::bind(address)
            .expect("normal server exit releases the loopback listener");
    }
}
