use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use tempfile::TempDir;

const TIMEOUT: Duration = Duration::from_secs(5);

struct ChildGuard {
    child: Option<Child>,
}

impl ChildGuard {
    fn spawn(arguments: &[&str]) -> Self {
        let child = Command::new(env!("CARGO_BIN_EXE_nativeinfer"))
            .args(arguments)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("nativeinfer starts");
        Self { child: Some(child) }
    }

    fn child_mut(&mut self) -> &mut Child {
        self.child.as_mut().expect("child is still managed")
    }

    fn terminate_and_wait(&mut self) {
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn wait_for_exit(&mut self, timeout: Duration) -> Option<std::process::ExitStatus> {
        let child = self.child.as_mut().expect("child is still managed");
        let deadline = std::time::Instant::now() + timeout;
        loop {
            if let Some(status) = child.try_wait().expect("child status is available") {
                return Some(status);
            }
            if std::time::Instant::now() >= deadline {
                return None;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn wait_with_output(mut self) -> Output {
        let child = self.child.as_mut().expect("child is still managed");
        let deadline = std::time::Instant::now() + TIMEOUT;
        let status = loop {
            if let Some(status) = child.try_wait().expect("child status is available") {
                break status;
            }
            if std::time::Instant::now() >= deadline {
                child.kill().expect("timed out child can be killed");
                break child.wait().expect("timed out child can be waited");
            }
            thread::sleep(Duration::from_millis(10));
        };
        let mut stdout_handle = child.stdout.take().expect("stdout is piped");
        let mut stderr_handle = child.stderr.take().expect("stderr is piped");
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        stdout_handle
            .read_to_end(&mut stdout)
            .expect("stdout drains");
        stderr_handle
            .read_to_end(&mut stderr)
            .expect("stderr drains");
        Output {
            status,
            stdout,
            stderr,
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        self.terminate_and_wait();
    }
}

fn read_stdout(stdout: impl Read + Send + 'static) -> (Receiver<String>, Receiver<String>) {
    let (first_sender, first_receiver) = mpsc::channel();
    let (complete_sender, complete_receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut first_line = String::new();
        let first_result = reader.read_line(&mut first_line);
        if first_result.is_ok() {
            let _ = first_sender.send(first_line.trim_end_matches(['\r', '\n']).to_owned());
        }
        let mut remaining = String::new();
        let _ = reader.read_to_string(&mut remaining);
        first_line.push_str(&remaining);
        let _ = complete_sender.send(first_line);
    });
    (first_receiver, complete_receiver)
}

fn assert_redacted_failure(output: Output, code: &str, message: &str, forbidden: &[&str]) {
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    let lines: Vec<_> = stderr.lines().filter(|line| !line.is_empty()).collect();
    assert_eq!(lines.len(), 1);
    let envelope: serde_json::Value = serde_json::from_str(lines[0]).expect("stderr is JSON");
    let object = envelope.as_object().expect("envelope is an object");
    assert_eq!(object.len(), 2);
    assert_eq!(envelope["code"], code);
    assert_eq!(envelope["message"], message);
    for value in forbidden {
        assert!(!stderr.contains(value), "stderr leaked {value:?}");
    }
}

fn read_complete_http_response(stream: &mut std::net::TcpStream) -> String {
    let mut response = Vec::new();
    while !response.ends_with(b"\r\n\r\n") {
        let mut byte = [0_u8; 1];
        stream
            .read_exact(&mut byte)
            .expect("HTTP response header reads");
        response.push(byte[0]);
    }

    let headers = std::str::from_utf8(&response).expect("HTTP response headers are UTF-8");
    let content_length = headers
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length").then(|| {
                value
                    .trim()
                    .parse::<usize>()
                    .expect("content length is numeric")
            })
        })
        .expect("health response has a content length");
    let body_start = response.len();
    response.resize(body_start + content_length, 0);
    stream
        .read_exact(&mut response[body_start..])
        .expect("HTTP response body reads");

    String::from_utf8(response).expect("HTTP response is UTF-8")
}

#[test]
fn serve_emits_one_readiness_line_and_answers_health() {
    let data_dir = TempDir::new().expect("temporary directory exists");
    let data_dir_text = data_dir.path().to_str().expect("temporary path is UTF-8");
    let mut guard = ChildGuard::spawn(&[
        "serve",
        "--bind",
        "127.0.0.1:0",
        "--data-dir",
        data_dir_text,
    ]);
    let stdout = guard.child_mut().stdout.take().expect("stdout is piped");
    let stderr = guard.child_mut().stderr.take().expect("stderr is piped");
    let (first_line, complete_stdout) = read_stdout(stdout);

    let ready_line = first_line
        .recv_timeout(TIMEOUT)
        .expect("readiness arrives promptly");
    let ready: serde_json::Value =
        serde_json::from_str(&ready_line).expect("readiness line is JSON");
    assert_eq!(ready["event"], "nativeinfer.ready");
    assert_eq!(ready["protocol_version"], "1");
    let base_url = ready["base_url"].as_str().expect("base URL is text");
    assert!(base_url.starts_with("http://127."));

    let address = base_url.trim_start_matches("http://");
    let mut stream = std::net::TcpStream::connect(address).expect("health listener is reachable");
    stream
        .set_read_timeout(Some(TIMEOUT))
        .expect("health read timeout is configured");
    stream
        .set_write_timeout(Some(TIMEOUT))
        .expect("health write timeout is configured");
    stream
        .write_all(
            b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .expect("health request writes");
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("health response reads");
    assert!(response.starts_with("HTTP/1.1 200"));
    assert!(response.contains("\"status\":\"ready\""));

    guard.terminate_and_wait();
    let stdout = complete_stdout
        .recv_timeout(TIMEOUT)
        .expect("stdout drains after termination");
    assert_eq!(stdout.lines().count(), 1);
    assert_eq!(stdout.trim_end(), ready_line);
    let mut stderr_text = String::new();
    BufReader::new(stderr)
        .read_to_string(&mut stderr_text)
        .expect("stderr drains");
    assert!(stderr_text.is_empty());
}

#[test]
fn serve_rejects_non_loopback_bind_without_leaking_address() {
    let data_dir = TempDir::new().expect("temporary directory exists");
    let path = data_dir.path().to_str().expect("temporary path is UTF-8");
    let output =
        ChildGuard::spawn(&["serve", "--bind", "0.0.0.0:0", "--data-dir", path]).wait_with_output();
    assert_redacted_failure(
        output,
        "config.non_loopback_bind",
        "listener address must be loopback",
        &["0.0.0.0:0", path],
    );
}

#[test]
fn serve_redacts_unavailable_data_directory() {
    let file = tempfile::NamedTempFile::new().expect("temporary file exists");
    let path = file.path().to_str().expect("temporary path is UTF-8");
    let unavailable = format!("{path}/child");
    let output = ChildGuard::spawn(&["serve", "--bind", "127.0.0.1:0", "--data-dir", &unavailable])
        .wait_with_output();
    assert_redacted_failure(
        output,
        "service.data_dir_unavailable",
        "data directory is unavailable",
        &[path, &unavailable],
    );
}

#[test]
fn serve_redacts_listener_bind_failure() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("test listener binds");
    let address = listener
        .local_addr()
        .expect("test listener has address")
        .to_string();
    let data_dir = TempDir::new().expect("temporary directory exists");
    let path = data_dir.path().to_str().expect("temporary path is UTF-8");
    let output =
        ChildGuard::spawn(&["serve", "--bind", &address, "--data-dir", path]).wait_with_output();
    assert_redacted_failure(
        output,
        "service.bind_failed",
        "loopback listener could not be started",
        &[&address, path],
    );
}

#[test]
fn serve_redacts_invalid_arguments() {
    let data_dir = TempDir::new().expect("temporary directory exists");
    let path = data_dir.path().to_str().expect("temporary path is UTF-8");
    let output = ChildGuard::spawn(&["serve", "--bind", "not-an-address", "--data-dir", path])
        .wait_with_output();
    assert_redacted_failure(
        output,
        "config.invalid_arguments",
        "command-line arguments are invalid",
        &["not-an-address", path],
    );
}

#[test]
fn doctor_outputs_target_facts_as_json() {
    let output = ChildGuard::spawn(&["doctor", "--format", "json"]).wait_with_output();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("doctor output is JSON");
    for field in ["service_version", "os", "arch"] {
        assert!(report[field].as_str().is_some(), "{field} is a string");
    }
}

#[test]
fn serve_remains_available_without_a_shutdown_signal_past_drain_deadline() {
    let data_dir = TempDir::new().expect("temporary directory exists");
    let data_dir_text = data_dir.path().to_str().expect("temporary path is UTF-8");
    let mut guard = ChildGuard::spawn(&[
        "serve",
        "--bind",
        "127.0.0.1:0",
        "--data-dir",
        data_dir_text,
    ]);
    let stdout = guard.child_mut().stdout.take().expect("stdout is piped");
    let stderr = guard.child_mut().stderr.take().expect("stderr is piped");
    let (first_line, complete_stdout) = read_stdout(stdout);
    let ready_line = first_line
        .recv_timeout(TIMEOUT)
        .expect("readiness arrives promptly");
    let ready: serde_json::Value =
        serde_json::from_str(&ready_line).expect("readiness line is JSON");

    thread::sleep(Duration::from_millis(2500));
    assert!(
        guard
            .child_mut()
            .try_wait()
            .expect("child status is available")
            .is_none(),
        "service must remain running until an actual shutdown signal"
    );

    let address = ready["base_url"]
        .as_str()
        .expect("base URL is text")
        .trim_start_matches("http://");
    let mut stream = std::net::TcpStream::connect(address).expect("health listener is reachable");
    stream
        .set_read_timeout(Some(TIMEOUT))
        .expect("health read timeout is configured");
    stream
        .write_all(
            b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .expect("health request writes");
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("health response reads");
    assert!(response.starts_with("HTTP/1.1 200"));

    guard.terminate_and_wait();
    let stdout = complete_stdout
        .recv_timeout(TIMEOUT)
        .expect("stdout drains after termination");
    assert_eq!(stdout.lines().count(), 1);
    let mut stderr_text = String::new();
    BufReader::new(stderr)
        .read_to_string(&mut stderr_text)
        .expect("stderr drains");
    assert!(stderr_text.is_empty());
}

#[test]
fn serve_closes_an_incomplete_http_header_without_stopping_the_service() {
    let data_dir = TempDir::new().expect("temporary directory exists");
    let data_dir_text = data_dir.path().to_str().expect("temporary path is UTF-8");
    let mut guard = ChildGuard::spawn(&[
        "serve",
        "--bind",
        "127.0.0.1:0",
        "--data-dir",
        data_dir_text,
    ]);
    let stdout = guard.child_mut().stdout.take().expect("stdout is piped");
    let stderr = guard.child_mut().stderr.take().expect("stderr is piped");
    let (first_line, complete_stdout) = read_stdout(stdout);
    let ready_line = first_line
        .recv_timeout(TIMEOUT)
        .expect("readiness arrives promptly");
    let ready: serde_json::Value =
        serde_json::from_str(&ready_line).expect("readiness line is JSON");
    let address = ready["base_url"]
        .as_str()
        .expect("base URL is text")
        .trim_start_matches("http://");

    let mut incomplete = std::net::TcpStream::connect(address).expect("listener is reachable");
    incomplete
        .set_read_timeout(Some(Duration::from_secs(4)))
        .expect("header read timeout is configured");
    incomplete
        .write_all(b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\n")
        .expect("incomplete header writes");
    let mut byte = [0_u8; 1];
    match incomplete.read(&mut byte) {
        Ok(0) => {}
        Ok(_) => panic!("incomplete header unexpectedly received a response"),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::ConnectionAborted
                    | std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::UnexpectedEof
            ) => {}
        Err(error) => panic!("incomplete header was not closed before the deadline: {error}"),
    }
    assert!(
        guard
            .child_mut()
            .try_wait()
            .expect("child status is available")
            .is_none(),
        "header deadline must not stop the service"
    );

    let mut health = std::net::TcpStream::connect(address).expect("health listener is reachable");
    health
        .set_read_timeout(Some(TIMEOUT))
        .expect("health read timeout is configured");
    health
        .write_all(
            b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .expect("health request writes");
    let mut response = String::new();
    health
        .read_to_string(&mut response)
        .expect("health response reads");
    assert!(response.starts_with("HTTP/1.1 200"));

    guard.terminate_and_wait();
    let stdout = complete_stdout
        .recv_timeout(TIMEOUT)
        .expect("stdout drains after termination");
    assert_eq!(stdout.lines().count(), 1);
    let mut stderr_text = String::new();
    BufReader::new(stderr)
        .read_to_string(&mut stderr_text)
        .expect("stderr drains");
    assert!(stderr_text.is_empty());
}

#[test]
fn serve_closes_an_incomplete_keep_alive_header_without_stopping_the_service() {
    let data_dir = TempDir::new().expect("temporary directory exists");
    let data_dir_text = data_dir.path().to_str().expect("temporary path is UTF-8");
    let mut guard = ChildGuard::spawn(&[
        "serve",
        "--bind",
        "127.0.0.1:0",
        "--data-dir",
        data_dir_text,
    ]);
    let stdout = guard.child_mut().stdout.take().expect("stdout is piped");
    let stderr = guard.child_mut().stderr.take().expect("stderr is piped");
    let (first_line, complete_stdout) = read_stdout(stdout);
    let ready_line = first_line
        .recv_timeout(TIMEOUT)
        .expect("readiness arrives promptly");
    let ready: serde_json::Value =
        serde_json::from_str(&ready_line).expect("readiness line is JSON");
    let address = ready["base_url"]
        .as_str()
        .expect("base URL is text")
        .trim_start_matches("http://");

    let mut keep_alive = std::net::TcpStream::connect(address).expect("listener is reachable");
    keep_alive
        .set_read_timeout(Some(TIMEOUT))
        .expect("health read timeout is configured");
    keep_alive
        .write_all(b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .expect("first health request writes");
    let first_response = read_complete_http_response(&mut keep_alive);
    assert!(first_response.starts_with("HTTP/1.1 200"));
    assert!(first_response.contains("\"status\":\"ready\""));
    let first_headers = first_response
        .split("\r\n\r\n")
        .next()
        .expect("HTTP response has headers");
    assert!(
        !first_headers.lines().any(|line| {
            line.split_once(':').is_some_and(|(name, value)| {
                name.eq_ignore_ascii_case("connection")
                    && value
                        .split(',')
                        .any(|directive| directive.trim().eq_ignore_ascii_case("close"))
            })
        }),
        "first health response must not ask the client to close the keep-alive connection"
    );
    keep_alive
        .set_nonblocking(true)
        .expect("keep-alive probe becomes nonblocking");
    let mut persistence_probe = [0_u8; 1];
    match keep_alive.read(&mut persistence_probe) {
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
        Ok(0) => panic!("keep-alive connection closed after the first health response"),
        Ok(_) => panic!("keep-alive probe unexpectedly received response data"),
        Err(error) => panic!("keep-alive probe failed: {error}"),
    }
    keep_alive
        .set_nonblocking(false)
        .expect("keep-alive probe restores blocking mode");

    keep_alive
        .set_read_timeout(Some(Duration::from_secs(4)))
        .expect("header read timeout is configured");
    let deadline_started = Instant::now();
    keep_alive
        .write_all(b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\n")
        .expect("incomplete keep-alive header writes");
    let mut byte = [0_u8; 1];
    match keep_alive.read(&mut byte) {
        Ok(0) => {}
        Ok(_) => panic!("incomplete keep-alive header unexpectedly received a response"),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::ConnectionAborted
                    | std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::UnexpectedEof
            ) => {}
        Err(error) => {
            panic!("incomplete keep-alive header was not closed before the deadline: {error}")
        }
    }
    assert!(
        deadline_started.elapsed() >= Duration::from_millis(500),
        "keep-alive connection must not close immediately before the header deadline"
    );
    assert!(
        deadline_started.elapsed() <= Duration::from_secs(3),
        "keep-alive header must close near the two-second normal-operation deadline"
    );
    assert!(
        guard
            .child_mut()
            .try_wait()
            .expect("child status is available")
            .is_none(),
        "keep-alive header deadline must not stop the service"
    );

    let mut health = std::net::TcpStream::connect(address).expect("health listener is reachable");
    health
        .set_read_timeout(Some(TIMEOUT))
        .expect("health read timeout is configured");
    health
        .write_all(
            b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .expect("health request writes");
    let mut response = String::new();
    health
        .read_to_string(&mut response)
        .expect("health response reads");
    assert!(response.starts_with("HTTP/1.1 200"));

    guard.terminate_and_wait();
    let stdout = complete_stdout
        .recv_timeout(TIMEOUT)
        .expect("stdout drains after termination");
    assert_eq!(stdout.lines().count(), 1);
    let mut stderr_text = String::new();
    BufReader::new(stderr)
        .read_to_string(&mut stderr_text)
        .expect("stderr drains");
    assert!(stderr_text.is_empty());
}

#[cfg(unix)]
#[test]
fn serve_terminates_after_sigterm_despite_an_incomplete_http_request() {
    let data_dir = TempDir::new().expect("temporary directory exists");
    let data_dir_text = data_dir.path().to_str().expect("temporary path is UTF-8");
    let mut guard = ChildGuard::spawn(&[
        "serve",
        "--bind",
        "127.0.0.1:0",
        "--data-dir",
        data_dir_text,
    ]);
    let stdout = guard.child_mut().stdout.take().expect("stdout is piped");
    let stderr = guard.child_mut().stderr.take().expect("stderr is piped");
    let (first_line, complete_stdout) = read_stdout(stdout);
    let ready_line = first_line
        .recv_timeout(TIMEOUT)
        .expect("readiness arrives promptly");
    let ready: serde_json::Value =
        serde_json::from_str(&ready_line).expect("readiness line is JSON");
    let address = ready["base_url"]
        .as_str()
        .expect("base URL is text")
        .trim_start_matches("http://");
    let mut stream = std::net::TcpStream::connect(address).expect("listener is reachable");
    stream
        .write_all(b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\n")
        .expect("incomplete request writes");

    let signal_started = Instant::now();
    let signal_status = Command::new("kill")
        .args(["-TERM", &guard.child_mut().id().to_string()])
        .status()
        .expect("SIGTERM command runs");
    assert!(signal_status.success(), "SIGTERM is delivered");
    let status = guard
        .wait_for_exit(TIMEOUT)
        .expect("service exits without a forced kill");
    assert!(status.success(), "service exits cleanly after SIGTERM");
    assert!(
        signal_started.elapsed() <= Duration::from_secs(3),
        "service drain must remain bounded near two seconds"
    );
    drop(stream);

    let stdout = complete_stdout
        .recv_timeout(TIMEOUT)
        .expect("stdout drains after graceful termination");
    assert_eq!(stdout.lines().count(), 1);
    assert_eq!(stdout.trim_end(), ready_line);
    let mut stderr_text = String::new();
    BufReader::new(stderr)
        .read_to_string(&mut stderr_text)
        .expect("stderr drains");
    assert!(stderr_text.is_empty());
}

#[test]
fn serve_bounds_accepted_incomplete_connections_before_accepting_health() {
    const MAX_ACTIVE_CONNECTIONS: usize = 32;

    let data_dir = TempDir::new().expect("temporary directory exists");
    let data_dir_text = data_dir.path().to_str().expect("temporary path is UTF-8");
    let mut guard = ChildGuard::spawn(&[
        "serve",
        "--bind",
        "127.0.0.1:0",
        "--data-dir",
        data_dir_text,
    ]);
    let stdout = guard.child_mut().stdout.take().expect("stdout is piped");
    let stderr = guard.child_mut().stderr.take().expect("stderr is piped");
    let (first_line, complete_stdout) = read_stdout(stdout);
    let ready_line = first_line
        .recv_timeout(TIMEOUT)
        .expect("readiness arrives promptly");
    let ready: serde_json::Value =
        serde_json::from_str(&ready_line).expect("readiness line is JSON");
    let address = ready["base_url"]
        .as_str()
        .expect("base URL is text")
        .trim_start_matches("http://");

    let mut incomplete_connections = Vec::with_capacity(MAX_ACTIVE_CONNECTIONS);
    for _ in 0..MAX_ACTIVE_CONNECTIONS {
        let mut stream = std::net::TcpStream::connect(address)
            .expect("incomplete client connects to the loopback listener");
        stream
            .set_write_timeout(Some(TIMEOUT))
            .expect("incomplete client write timeout is configured");
        stream
            .write_all(b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\n")
            .expect("incomplete header writes");
        incomplete_connections.push(stream);
    }

    let health_started = Instant::now();
    let mut health = std::net::TcpStream::connect(address).expect("health client connects");
    health
        .set_read_timeout(Some(Duration::from_secs(4)))
        .expect("health read timeout is configured");
    health
        .write_all(
            b"GET /nativeinfer/v1/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .expect("health request writes while accepted capacity is occupied");
    let mut response = String::new();
    health
        .read_to_string(&mut response)
        .expect("health response reads after a header deadline frees capacity");
    let health_elapsed = health_started.elapsed();
    assert!(response.starts_with("HTTP/1.1 200"));
    assert!(
        health_elapsed >= Duration::from_secs(1),
        "health must remain queued while {MAX_ACTIVE_CONNECTIONS} accepted incomplete headers hold permits; elapsed: {health_elapsed:?}"
    );
    assert!(
        health_elapsed <= Duration::from_secs(4),
        "health must proceed after the two-second header deadline frees a permit; elapsed: {health_elapsed:?}"
    );
    drop(incomplete_connections);

    guard.terminate_and_wait();
    let stdout = complete_stdout
        .recv_timeout(TIMEOUT)
        .expect("stdout drains after termination");
    assert_eq!(stdout.lines().count(), 1);
    assert_eq!(stdout.trim_end(), ready_line);
    let mut stderr_text = String::new();
    BufReader::new(stderr)
        .read_to_string(&mut stderr_text)
        .expect("stderr drains");
    assert!(stderr_text.is_empty());
}

#[cfg(unix)]
#[test]
fn serve_exits_cleanly_when_sigterm_arrives_immediately_after_readiness() {
    let data_dir = TempDir::new().expect("temporary directory exists");
    let data_dir_text = data_dir.path().to_str().expect("temporary path is UTF-8");
    let mut guard = ChildGuard::spawn(&[
        "serve",
        "--bind",
        "127.0.0.1:0",
        "--data-dir",
        data_dir_text,
    ]);
    let stdout = guard.child_mut().stdout.take().expect("stdout is piped");
    let stderr = guard.child_mut().stderr.take().expect("stderr is piped");
    let (first_line, complete_stdout) = read_stdout(stdout);
    let ready_line = first_line
        .recv_timeout(TIMEOUT)
        .expect("readiness arrives promptly");

    let shutdown_started = Instant::now();
    let signal_status = Command::new("kill")
        .args(["-TERM", &guard.child_mut().id().to_string()])
        .status()
        .expect("SIGTERM command runs");
    assert!(signal_status.success(), "SIGTERM is delivered");
    let status = guard
        .wait_for_exit(Duration::from_secs(3))
        .expect("service exits without a forced kill");
    assert!(
        status.success(),
        "service exits cleanly after immediate SIGTERM"
    );
    assert!(
        shutdown_started.elapsed() <= Duration::from_secs(3),
        "immediate SIGTERM handling must remain bounded"
    );

    let stdout = complete_stdout
        .recv_timeout(TIMEOUT)
        .expect("stdout drains after graceful termination");
    assert_eq!(stdout.lines().count(), 1);
    assert_eq!(stdout.trim_end(), ready_line);
    let mut stderr_text = String::new();
    BufReader::new(stderr)
        .read_to_string(&mut stderr_text)
        .expect("stderr drains");
    assert!(stderr_text.is_empty());
}
