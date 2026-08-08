use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::ServiceError;

#[derive(Parser, Debug)]
#[command(name = "nativeinfer", version, about = "Local inference control plane")]
/// Launcher-facing command-line contract for the `nativeinfer` process.
///
/// `serve` is loopback-only and emits exactly one readiness record to stdout when
/// startup succeeds. Normal service logs and all service errors use stderr; a
/// launcher must treat the versioned readiness record as the only normal `serve`
/// stdout protocol. `doctor` is a separate, read-only diagnostic command whose
/// requested JSON report is its stdout contract. These are process-wire contracts,
/// not a commitment to a stable embeddable Rust SDK.
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
/// Commands exposed by the launcher-facing process contract.
pub enum Command {
    Serve(ServeArgs),
    Doctor(DoctorArgs),
}

#[derive(Args, Clone, Debug)]
/// Arguments for the loopback-only long-running service mode.
pub struct ServeArgs {
    #[arg(long, default_value = "127.0.0.1:0")]
    pub bind: SocketAddr,
    #[arg(long)]
    pub data_dir: PathBuf,
}

#[derive(Args, Clone, Debug)]
/// Arguments for the read-only diagnostic command.
pub struct DoctorArgs {
    #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
    pub format: OutputFormat,
}

#[derive(ValueEnum, Clone, Copy, Debug, Eq, PartialEq)]
/// Output formats currently supported by [`DoctorArgs`].
pub enum OutputFormat {
    Json,
}

pub fn validate_bind(address: SocketAddr) -> Result<SocketAddr, ServiceError> {
    if address.ip().is_loopback() {
        Ok(address)
    } else {
        Err(ServiceError::NonLoopbackBind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_loopback_bind() {
        let address = "0.0.0.0:0".parse().expect("test address is valid");
        let error = validate_bind(address).expect_err("wildcard bind must fail closed");
        assert_eq!(error.code(), "config.non_loopback_bind");
    }

    #[test]
    fn accepts_ipv4_and_ipv6_loopback_ranges() {
        let ipv4 = "127.42.0.9:0".parse().expect("IPv4 test address is valid");
        let ipv6 = "[::1]:0".parse().expect("IPv6 test address is valid");
        assert_eq!(validate_bind(ipv4).expect("127/8 is loopback"), ipv4);
        assert_eq!(
            validate_bind(ipv6).expect("IPv6 loopback is accepted"),
            ipv6
        );
    }
}
