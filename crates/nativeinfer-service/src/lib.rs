#![forbid(unsafe_code)]

pub mod cli;
pub mod http;
pub mod server;

use std::io::Write as _;

pub use cli::Cli;
use cli::Command;

#[derive(Debug, thiserror::Error)]
/// Stable, redacted process-failure categories for the launcher contract.
///
/// The public code and message intentionally exclude runtime sources, paths,
/// addresses, and environment data. This error type supports the versioned process
/// boundary only and does not establish a public Rust SDK stability guarantee.
pub enum ServiceError {
    #[error("command-line arguments are invalid")]
    InvalidArguments,
    #[error("listener address must be loopback")]
    NonLoopbackBind,
    #[error("data directory is unavailable")]
    DataDirUnavailable {
        #[source]
        source: std::io::Error,
    },
    #[error("loopback listener could not be started")]
    BindFailed {
        #[source]
        source: std::io::Error,
    },
    #[error("readiness event could not be written")]
    ReadinessWriteFailed,
    #[error("diagnostic output could not be written")]
    DiagnosticWriteFailed,
    #[error("service runtime stopped unexpectedly")]
    RuntimeFailed {
        #[source]
        source: std::io::Error,
    },
}

impl ServiceError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidArguments => "config.invalid_arguments",
            Self::NonLoopbackBind => "config.non_loopback_bind",
            Self::DataDirUnavailable { .. } => "service.data_dir_unavailable",
            Self::BindFailed { .. } => "service.bind_failed",
            Self::ReadinessWriteFailed => "service.readiness_write_failed",
            Self::DiagnosticWriteFailed => "service.diagnostic_write_failed",
            Self::RuntimeFailed { .. } => "service.runtime_failed",
        }
    }

    pub const fn public_message(&self) -> &'static str {
        match self {
            Self::InvalidArguments => "command-line arguments are invalid",
            Self::NonLoopbackBind => "listener address must be loopback",
            Self::DataDirUnavailable { .. } => "data directory is unavailable",
            Self::BindFailed { .. } => "loopback listener could not be started",
            Self::ReadinessWriteFailed => "readiness event could not be written",
            Self::DiagnosticWriteFailed => "diagnostic output could not be written",
            Self::RuntimeFailed { .. } => "service runtime stopped unexpectedly",
        }
    }
}

#[derive(Debug, serde::Serialize)]
/// Read-only JSON returned by `nativeinfer doctor --format json`.
///
/// This diagnostic command is separate from the normal `serve` readiness protocol;
/// it does not open a listener or change system state.
pub struct DoctorReport {
    pub service_version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
}

#[derive(serde::Serialize)]
/// Redacted JSON envelope written to stderr when process startup fails.
pub struct ErrorEnvelope<'a> {
    pub code: &'a str,
    pub message: &'a str,
}

impl<'a> From<&'a ServiceError> for ErrorEnvelope<'a> {
    fn from(error: &'a ServiceError) -> Self {
        Self {
            code: error.code(),
            message: error.public_message(),
        }
    }
}

/// Executes the selected launcher-facing command.
///
/// For `serve`, successful startup writes only the versioned readiness record to
/// stdout; normal service output and errors stay on stderr. The service enforces a
/// loopback listener boundary. The public process protocol is versioned at its wire
/// surfaces, while this Rust function is not a stable embeddable SDK commitment.
pub async fn run(cli: Cli) -> Result<(), ServiceError> {
    match cli.command {
        Command::Serve(args) => server::serve(args).await,
        Command::Doctor(_) => {
            let report = DoctorReport {
                service_version: env!("CARGO_PKG_VERSION"),
                os: std::env::consts::OS,
                arch: std::env::consts::ARCH,
            };
            let stdout = std::io::stdout();
            let mut stdout = stdout.lock();
            serde_json::to_writer(&mut stdout, &report)
                .map_err(|_| ServiceError::DiagnosticWriteFailed)?;
            stdout
                .write_all(b"\n")
                .map_err(|_| ServiceError::DiagnosticWriteFailed)?;
            stdout
                .flush()
                .map_err(|_| ServiceError::DiagnosticWriteFailed)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ServiceError;

    #[test]
    fn service_errors_have_fixed_public_contracts() {
        let cases = [
            (
                ServiceError::InvalidArguments,
                "config.invalid_arguments",
                "command-line arguments are invalid",
            ),
            (
                ServiceError::NonLoopbackBind,
                "config.non_loopback_bind",
                "listener address must be loopback",
            ),
            (
                ServiceError::DataDirUnavailable {
                    source: std::io::Error::other("/private/path"),
                },
                "service.data_dir_unavailable",
                "data directory is unavailable",
            ),
            (
                ServiceError::BindFailed {
                    source: std::io::Error::other("127.0.0.1:1234"),
                },
                "service.bind_failed",
                "loopback listener could not be started",
            ),
            (
                ServiceError::ReadinessWriteFailed,
                "service.readiness_write_failed",
                "readiness event could not be written",
            ),
            (
                ServiceError::DiagnosticWriteFailed,
                "service.diagnostic_write_failed",
                "diagnostic output could not be written",
            ),
            (
                ServiceError::RuntimeFailed {
                    source: std::io::Error::other("internal source"),
                },
                "service.runtime_failed",
                "service runtime stopped unexpectedly",
            ),
        ];

        for (error, code, message) in cases {
            assert_eq!(error.code(), code);
            assert_eq!(error.public_message(), message);
            assert_eq!(error.to_string(), message);
        }
    }
}
